//! Offline completeness check for an explicitly selected ticket form.
//! The separate path for a panel without a form stays outside this check.

use super::{validate_binding, TicketInteraction, TicketPanel};
use std::collections::{BTreeMap, BTreeSet};
use std::time::SystemTime;

/// Field metadata from the selected form. Positions retain their stored values.
#[derive(Clone, Copy)]
pub struct FormField<'a> {
    pub form_id: &'a str,
    pub field_id: &'a str,
    pub position: i32,
    pub required: bool,
}

/// The current definition with all fields resolved through this guild's form.
#[derive(Clone, Copy)]
pub struct TicketForm<'a> {
    pub guild_id: &'a str,
    pub panel_id: &'a str,
    pub form_id: &'a str,
    pub enabled: bool,
    pub as_of: SystemTime,
    pub fields: &'a [FormField<'a>],
}

/// A complete observation of one submission. An empty ID list means no
/// answers. The caller determines presence for each field type upstream.
#[derive(Clone, Copy)]
pub struct FormPresence<'a> {
    pub interaction: TicketInteraction<'a>,
    pub form_id: &'a str,
    pub as_of: SystemTime,
    pub answered_field_ids: &'a [&'a str],
}

/// Return missing required positions in display order, or an empty vector
/// when all required fields are present. None means unavailable and must
/// never be interpreted as a panel without a form.
///
/// Supply the current panel, authenticated interaction and signed form
/// selection independently of the submission, after the intake prerequisites.
/// Both sources must attest to their complete binding at the trusted instant.
/// Pass all candidates, or an empty slice for unknown or incomplete evidence.
/// No answers are read, no keys reserved and no ticket is opened.
pub fn missing_required_positions(
    trusted_guild_id: &str,
    panel: TicketPanel<'_>,
    request: TicketInteraction<'_>,
    selected_form_id: &str,
    as_of: SystemTime,
    forms: &[TicketForm<'_>],
    submissions: &[FormPresence<'_>],
) -> Option<Vec<i32>> {
    let ([form], [submission]) = (forms, submissions) else {
        return None;
    };
    let observed = submission.interaction;
    if !crate::valid_key_segment(selected_form_id)
        || !form.enabled
        || form.as_of != as_of
        || form.guild_id != trusted_guild_id
        || form.panel_id != panel.panel_id
        || form.form_id != selected_form_id
        || submission.as_of != as_of
        || submission.form_id != selected_form_id
        || observed.guild_id != request.guild_id
        || observed.panel_id != request.panel_id
        || observed.opener_user_id != request.opener_user_id
        || observed.interaction_id != request.interaction_id
    {
        return None;
    }
    // Validate the same panel binding without constructing intake keys.
    validate_binding(trusted_guild_id, panel, request).ok()?;

    let mut unanswered = BTreeSet::new();
    let mut ordered = BTreeMap::new();
    for field in form.fields {
        // A position must refer to just one question to give useful feedback.
        if field.form_id != selected_form_id
            || !crate::valid_key_segment(field.field_id)
            || !unanswered.insert(field.field_id)
            || ordered.insert(field.position, field).is_some()
        {
            return None;
        }
    }
    for &id in submission.answered_field_ids {
        // Removing once rejects both unknown and repeated field references.
        if !unanswered.remove(id) {
            return None;
        }
    }

    Some(
        ordered
            .into_iter()
            .filter_map(|(position, field)| {
                (field.required && unanswered.contains(field.field_id)).then_some(position)
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    const PANEL: TicketPanel<'static> = TicketPanel {
        guild_id: "guild-A",
        panel_id: "panel-B",
        enabled: true,
    };
    const REQUEST: TicketInteraction<'static> = TicketInteraction {
        guild_id: PANEL.guild_id,
        panel_id: PANEL.panel_id,
        opener_user_id: "opener-C",
        interaction_id: "00042",
    };
    const FIRST: FormField<'static> = FormField {
        form_id: "form-D",
        field_id: "field-A",
        position: 2,
        required: true,
    };
    const SECOND: FormField<'static> = FormField {
        field_id: "field-B",
        position: 8,
        ..FIRST
    };
    const OPTIONAL: FormField<'static> = FormField {
        field_id: "field-C",
        position: 4,
        required: false,
        ..FIRST
    };
    const FORM: TicketForm<'static> = TicketForm {
        guild_id: PANEL.guild_id,
        panel_id: PANEL.panel_id,
        form_id: FIRST.form_id,
        enabled: true,
        as_of: UNIX_EPOCH,
        fields: &[SECOND, OPTIONAL, FIRST],
    };
    const ANSWERS: FormPresence<'static> = FormPresence {
        interaction: REQUEST,
        form_id: FORM.form_id,
        as_of: UNIX_EPOCH,
        answered_field_ids: &[SECOND.field_id, FIRST.field_id],
    };

    fn check(forms: &[TicketForm<'_>], submissions: &[FormPresence<'_>]) -> Option<Vec<i32>> {
        missing_required_positions(
            PANEL.guild_id,
            PANEL,
            REQUEST,
            FORM.form_id,
            UNIX_EPOCH,
            forms,
            submissions,
        )
    }

    fn reject(change: impl FnOnce(&mut TicketForm<'static>, &mut FormPresence<'static>)) {
        let (mut form, mut submission) = (FORM, ANSWERS);
        change(&mut form, &mut submission);
        assert!(check(&[form], &[submission]).is_none());
    }

    #[test]
    fn reports_only_required_positions_in_display_order() {
        fn inspect(ids: &[&str]) -> Option<Vec<i32>> {
            let submission = FormPresence {
                answered_field_ids: ids,
                ..ANSWERS
            };
            check(&[FORM], &[submission])
        }
        assert_eq!(inspect(&[]), Some(vec![2, 8]));
        assert_eq!(
            inspect(&[OPTIONAL.field_id, SECOND.field_id]),
            Some(vec![2])
        );
        assert_eq!(inspect(&[FIRST.field_id]), Some(vec![8]));
        assert_eq!(check(&[FORM], &[ANSWERS]), Some(vec![]));
    }

    #[test]
    fn an_empty_optional_submission_is_distinct_from_an_unavailable_one() {
        let form = TicketForm {
            fields: &[OPTIONAL],
            ..FORM
        };
        let submitted = FormPresence {
            answered_field_ids: &[],
            ..ANSWERS
        };
        assert_eq!(check(&[form], &[]), None);
        assert_eq!(check(&[form], &[submitted]), Some(vec![]));
    }

    #[test]
    fn rejects_unknown_or_duplicate_presence_even_for_optional_fields() {
        reject(|_, s| s.answered_field_ids = &["field-a", FIRST.field_id]);
        reject(|_, s| s.answered_field_ids = &["*", FIRST.field_id]);
        reject(|_, s| s.answered_field_ids = &[OPTIONAL.field_id; 2]);
    }

    #[test]
    fn rejects_ambiguous_or_foreign_fields_before_returning_positions() {
        let reject_field = |change: fn(&mut FormField<'static>)| {
            let mut fields = [FIRST, SECOND, OPTIONAL];
            change(&mut fields[2]);
            let form = TicketForm {
                fields: &fields,
                ..FORM
            };
            assert!(check(&[form], &[ANSWERS]).is_none());
        };
        reject_field(|field| field.form_id = "other-form");
        reject_field(|field| field.field_id = FIRST.field_id);
        reject_field(|field| field.position = FIRST.position);
        reject_field(|field| field.field_id = "bad:id");
    }

    #[test]
    fn requires_unique_current_enabled_records() {
        assert!(check(&[], &[ANSWERS]).is_none());
        assert!(check(&[FORM, FORM], &[ANSWERS]).is_none());
        assert!(check(&[FORM], &[]).is_none());
        assert!(check(&[FORM], &[ANSWERS, ANSWERS]).is_none());
        for as_of in [
            UNIX_EPOCH - Duration::from_secs(1),
            UNIX_EPOCH + Duration::from_secs(1),
        ] {
            reject(|form, _| form.as_of = as_of);
            reject(|_, submission| submission.as_of = as_of);
        }
        reject(|form, _| form.enabled = false);
        reject(|form, _| form.guild_id = "guild-a");
        reject(|form, _| form.panel_id = "panel-b");
        reject(|form, _| form.form_id = "form-d");
    }

    #[test]
    fn cannot_rebind_complete_answers_to_another_interaction_or_form() {
        reject(|_, s| s.interaction.guild_id = "guild-a");
        reject(|_, s| s.interaction.panel_id = "panel-b");
        reject(|_, s| s.interaction.opener_user_id = "opener-c");
        reject(|_, s| s.interaction.interaction_id = "42");
        reject(|_, s| s.form_id = "form-d");
    }

    #[test]
    fn matching_metadata_cannot_override_intake_or_selected_form() {
        let inspect = |guild, panel, request, selected| {
            let observed = FormPresence {
                interaction: request,
                ..ANSWERS
            };
            missing_required_positions(
                guild,
                panel,
                request,
                selected,
                UNIX_EPOCH,
                &[FORM],
                &[observed],
            )
        };
        let disabled = TicketPanel {
            enabled: false,
            ..PANEL
        };
        let invalid = TicketInteraction {
            opener_user_id: "*",
            ..REQUEST
        };
        assert!(inspect("guild-a", PANEL, REQUEST, FORM.form_id).is_none());
        assert!(inspect(PANEL.guild_id, disabled, REQUEST, FORM.form_id).is_none());
        assert!(inspect(PANEL.guild_id, PANEL, REQUEST, "other-form").is_none());
        assert!(inspect(PANEL.guild_id, PANEL, invalid, FORM.form_id).is_none());
    }
}
