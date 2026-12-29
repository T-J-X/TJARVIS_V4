//! Field layout for a single application draft. Labels, options, answers
//! and reviewer notes stay outside this private preview.

use super::ApplicationForm;
use std::{
    collections::{BTreeMap, HashSet},
    fmt,
    time::SystemTime,
};

/// Resolve the guild through this field's own parent form. Preserve the
/// stored position, including gaps, and use canonical opaque identifiers.
#[derive(Clone, Copy)]
pub struct FieldRow<'a> {
    pub guild_id: &'a str,
    pub form_id: &'a str,
    pub field_id: &'a str,
    pub as_of: SystemTime,
    pub position: i32,
    pub field_type: &'a str,
    pub required: bool,
}

/// One current form and its complete, bounded field projection. Use `None`
/// for an uncertain or partial read. Only a verified empty draft has `Some(&[])`.
#[derive(Clone, Copy)]
pub struct DraftSnapshot<'a> {
    pub form: ApplicationForm<'a>,
    pub as_of: SystemTime,
    pub fields: Option<&'a [FieldRow<'a>]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    ShortText,
    LongText,
    MultipleChoice,
    YesNo,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct FieldPreview {
    pub position: i32,
    pub kind: FieldKind,
    pub required: bool,
}

impl fmt::Debug for FieldPreview {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FieldPreview([redacted])")
    }
}

/// After checking private access, supply the independently selected guild,
/// form and evaluation instant. Refresh the entire read on each preview and
/// pass every candidate without filtering out conflicts. The observation
/// instant records when the source confirmed the entire read.
///
/// Return no layout for missing or ambiguous evidence. A layout contains
/// only structural metadata and cannot establish readiness to publish.
pub fn preview_fields(
    trusted_guild_id: &str,
    selected_form_id: &str,
    as_of: SystemTime,
    snapshots: &[DraftSnapshot<'_>],
) -> Option<Vec<FieldPreview>> {
    let [snapshot] = snapshots else {
        return None;
    };
    let form = snapshot.form;
    if !crate::valid_key_segment(trusted_guild_id)
        || !crate::valid_key_segment(selected_form_id)
        || form.guild_id != trusted_guild_id
        || form.form_id != selected_form_id
        || form.status != "draft"
        || snapshot.as_of != as_of
    {
        return None;
    }

    let mut ids = HashSet::new();
    let mut layout = BTreeMap::new();
    for row in snapshot.fields? {
        if row.guild_id != trusted_guild_id
            || row.form_id != selected_form_id
            || row.as_of != as_of
            || !crate::valid_key_segment(row.field_id)
            || !ids.insert(row.field_id)
        {
            return None;
        }
        let kind = match row.field_type {
            "short_text" => FieldKind::ShortText,
            "long_text" => FieldKind::LongText,
            "multiple_choice" => FieldKind::MultipleChoice,
            "yes_no" => FieldKind::YesNo,
            _ => return None,
        };
        let field = FieldPreview {
            position: row.position,
            kind,
            required: row.required,
        };
        if layout.insert(row.position, field).is_some() {
            return None;
        }
    }
    Some(layout.into_values().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const FORM: ApplicationForm<'static> = ApplicationForm {
        guild_id: "guild-A",
        form_id: "form-B",
        status: "draft",
        review_channel_id: None,
    };
    const FIRST: FieldRow<'static> = FieldRow {
        guild_id: FORM.guild_id,
        form_id: FORM.form_id,
        field_id: "first",
        as_of: UNIX_EPOCH,
        position: 2,
        field_type: "short_text",
        required: true,
    };
    const SECOND: FieldRow<'static> = FieldRow {
        field_id: "second",
        position: 7,
        field_type: "long_text",
        required: false,
        ..FIRST
    };
    const EMPTY: DraftSnapshot<'static> = DraftSnapshot {
        form: FORM,
        as_of: UNIX_EPOCH,
        fields: Some(&[]),
    };

    fn show(rows: &[FieldRow<'_>]) -> Option<Vec<FieldPreview>> {
        let read = DraftSnapshot {
            form: FORM,
            as_of: UNIX_EPOCH,
            fields: Some(rows),
        };
        preview_fields(FORM.guild_id, FORM.form_id, UNIX_EPOCH, &[read])
    }

    #[test]
    fn every_kind_preserves_its_required_flag_and_stored_position() {
        let choice = FieldRow {
            field_id: "choice",
            position: 4,
            field_type: "multiple_choice",
            ..FIRST
        };
        let yes_no = FieldRow {
            field_id: "boolean",
            position: -1,
            field_type: "yes_no",
            ..SECOND
        };
        let layout = show(&[SECOND, choice, yes_no, FIRST]).unwrap();
        assert_eq!(layout, show(&[FIRST, yes_no, choice, SECOND]).unwrap());
        let fields: Vec<_> = layout
            .iter()
            .map(|f| (f.position, f.kind, f.required))
            .collect();
        assert_eq!(
            fields,
            [
                (-1, FieldKind::YesNo, false),
                (2, FieldKind::ShortText, true),
                (4, FieldKind::MultipleChoice, true),
                (7, FieldKind::LongText, false),
            ]
        );
        assert_eq!(format!("{:?}", layout[0]), "FieldPreview([redacted])");
        assert_eq!(format!("{:#?}", layout[0]), "FieldPreview([redacted])");
    }

    #[test]
    fn only_one_current_draft_can_confirm_an_empty_layout() {
        let preview = |forms: &[DraftSnapshot<'_>]| {
            preview_fields(FORM.guild_id, FORM.form_id, UNIX_EPOCH, forms)
        };
        assert_eq!(preview(&[EMPTY]), Some(vec![]));
        assert_eq!(preview(&[]), None);
        assert_eq!(preview(&[EMPTY, EMPTY]), None);
        assert_eq!(
            preview(&[DraftSnapshot {
                fields: None,
                ..EMPTY
            }]),
            None
        );
        for status in ["live", "archived", "DRAFT", "draft ", ""] {
            let other = DraftSnapshot {
                form: ApplicationForm { status, ..FORM },
                ..EMPTY
            };
            assert_eq!(preview(&[other]), None);
            assert_eq!(preview(&[other, EMPTY]), None);
            assert_eq!(preview(&[EMPTY, other]), None);
        }
    }

    #[test]
    fn a_single_conflicting_field_withholds_the_whole_layout() {
        for bad in [
            FIRST,
            FieldRow {
                field_id: FIRST.field_id,
                ..SECOND
            },
            FieldRow {
                position: FIRST.position,
                ..SECOND
            },
            FieldRow {
                field_type: "SHORT_TEXT",
                ..SECOND
            },
            FieldRow {
                field_type: "yes_no ",
                ..SECOND
            },
            FieldRow {
                field_type: "unknown",
                ..SECOND
            },
            FieldRow {
                field_id: "*",
                ..SECOND
            },
            FieldRow {
                field_id: "field:id",
                ..SECOND
            },
            FieldRow {
                guild_id: "guild-a",
                ..SECOND
            },
            FieldRow {
                form_id: "form-b",
                ..SECOND
            },
        ] {
            assert_eq!(show(&[FIRST, bad]), None);
            assert_eq!(show(&[bad, FIRST]), None);
        }
    }

    #[test]
    fn independently_selected_scope_and_instant_apply_to_empty_and_nonempty_reads() {
        let tick = Duration::from_secs(1);
        let now = UNIX_EPOCH + tick;
        for as_of in [UNIX_EPOCH, now + tick] {
            let rows = [FieldRow { as_of, ..FIRST }];
            let current = DraftSnapshot {
                form: FORM,
                as_of: now,
                fields: Some(&rows),
            };
            let stale = DraftSnapshot { as_of, ..current };
            for read in [current, stale, DraftSnapshot { as_of, ..EMPTY }] {
                assert_eq!(
                    preview_fields(FORM.guild_id, FORM.form_id, now, &[read]),
                    None
                );
            }
        }
        for (guild_id, form_id) in [("other", FORM.form_id), (FORM.guild_id, "other")] {
            assert_eq!(
                preview_fields(guild_id, form_id, UNIX_EPOCH, &[EMPTY]),
                None
            );
        }
        for bad in ["", "*", " id", "x:y", "id\0"] {
            for (guild_id, form_id) in [(bad, FORM.form_id), (FORM.guild_id, bad)] {
                let form = ApplicationForm {
                    guild_id,
                    form_id,
                    ..FORM
                };
                let read = DraftSnapshot { form, ..EMPTY };
                assert_eq!(preview_fields(guild_id, form_id, UNIX_EPOCH, &[read]), None);
            }
        }
    }
}
