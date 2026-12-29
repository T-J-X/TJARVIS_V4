//! Private layout reads after the caller independently checks access.
//! Each synthetic guild uses its own fixture with the same local keys.
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_modules::applications::{
    draft::{preview_fields, DraftSnapshot, FieldKind, FieldPreview, FieldRow},
    ApplicationForm,
};

const EAST: ApplicationForm<'static> = ApplicationForm {
    guild_id: "east",
    form_id: "form",
    status: "draft",
    review_channel_id: Some("east-review"),
};
const FIELD: FieldRow<'static> = FieldRow {
    guild_id: EAST.guild_id,
    form_id: EAST.form_id,
    field_id: "field",
    as_of: UNIX_EPOCH,
    position: 4,
    field_type: "short_text",
    required: true,
};

// Deliberately exhaustive. Adding any identifier or new payload to the
// public result must prompt a review of what leaves the private read.
fn only_field(result: Option<Vec<FieldPreview>>) -> (i32, FieldKind, bool) {
    let layout = result.expect("expected a complete draft");
    let [FieldPreview {
        position,
        kind,
        required,
    }] = layout.as_slice()
    else {
        panic!("expected one field");
    };
    (*position, *kind, *required)
}

#[test]
fn switching_guilds_requires_the_new_form_and_its_own_fields() {
    let east_fields = [FIELD];
    let east = DraftSnapshot {
        form: EAST,
        as_of: UNIX_EPOCH,
        fields: Some(&east_fields),
    };
    let west_fields = [FieldRow {
        guild_id: "west",
        field_type: "yes_no",
        required: false,
        ..FIELD
    }];
    let west = DraftSnapshot {
        form: ApplicationForm {
            guild_id: "west",
            review_channel_id: None,
            ..EAST
        },
        as_of: UNIX_EPOCH,
        fields: Some(&west_fields),
    };
    let select = |guild: &str, snapshot: DraftSnapshot<'_>| {
        preview_fields(guild, "form", UNIX_EPOCH, &[snapshot])
    };
    assert!(only_field(select("east", east)) == (4, FieldKind::ShortText, true));
    assert!(select("west", east).is_none());
    // Either half of a late response from the previous guild spoils the read.
    let old_header = DraftSnapshot {
        form: east.form,
        ..west
    };
    let old_fields = DraftSnapshot {
        fields: east.fields,
        ..west
    };
    assert!(select("west", old_header).is_none());
    assert!(select("west", old_fields).is_none());
    assert!(only_field(select("west", west)) == (4, FieldKind::YesNo, false));

    let now = UNIX_EPOCH + Duration::from_secs(1);
    let back = |read: DraftSnapshot<'_>| preview_fields("east", "form", now, &[read]);
    assert!(back(east).is_none());
    let revised = [FieldRow {
        as_of: now,
        required: false,
        ..FIELD
    }];
    let current = DraftSnapshot {
        as_of: now,
        fields: Some(&revised),
        ..east
    };
    assert!(only_field(back(current)) == (4, FieldKind::ShortText, false));
}

#[test]
fn changing_private_keys_alone_does_not_change_the_layout() {
    let read = |field_id: &str, review_channel_id: &str| {
        let form = ApplicationForm {
            review_channel_id: Some(review_channel_id),
            ..EAST
        };
        let fields = [FieldRow { field_id, ..FIELD }];
        let snapshot = DraftSnapshot {
            form,
            as_of: UNIX_EPOCH,
            fields: Some(&fields),
        };
        preview_fields("east", "form", UNIX_EPOCH, &[snapshot]).unwrap()
    };
    let first = read("field-1", "review-1");
    assert!(first == read("field-2", "review-1"));
    assert!(first == read("field-1", "review-2"));
    assert_eq!(format!("{first:?}"), "[FieldPreview([redacted])]");
}
