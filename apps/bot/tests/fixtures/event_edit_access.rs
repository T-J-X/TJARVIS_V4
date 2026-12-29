//! A valid plan and a current editor decision are independent prerequisites.
use super::{plan, rows, CompiledRuntimeConfig};
use std::time::{Duration, UNIX_EPOCH};
use tjarvis_bot::events::preview_compiled_occurrence_edit;
use tjarvis_modules::events::{
    conflicts::ScheduleRow,
    occurrence_edit::{EditAccess, EditAction, Editor, OccurrenceEdit, ScheduledOccurrence},
    recurrence::{Occurrence, SeriesDraft},
    EventInstance,
};

#[test]
fn worker_grants_cannot_replace_edit_rights_or_follow_a_fresh_plan() {
    let now = UNIX_EPOCH + Duration::from_secs(1_798_934_400);
    let hour = Duration::from_secs(3600);
    let editor = Editor {
        guild_id: "guild-a",
        user_id: "manager",
        as_of: now,
    };
    let series = SeriesDraft {
        guild_id: editor.guild_id,
        start_at: now + hour,
        end_at: None,
        timezone: "UTC",
        recurrence_rule: "FREQ=DAILY;COUNT=2",
    };
    let original = Occurrence {
        start_at: series.start_at,
        end_at: None,
    };
    let edit = OccurrenceEdit {
        series_id: "team-b",
        event_instance_id: "first",
        original,
        action: EditAction::Cancel,
    };
    let allowed = EditAccess {
        editor_user_id: editor.user_id,
        as_of: now,
        series,
        edit,
        events_enabled: true,
        entitled: true,
        can_view_series: true,
        action_authorized: true,
    };
    let attached = [ScheduledOccurrence {
        series: ScheduleRow {
            schedule_id: edit.series_id,
            as_of: now,
            draft: series,
        },
        series_status: "active",
        instance: EventInstance {
            guild_id: editor.guild_id,
            id: edit.event_instance_id,
            status: "scheduled",
        },
        instance_series_id: Some(edit.series_id),
        instance_timezone: "UTC",
        instance_as_of: now,
        slot: original,
    }];
    let mut input = rows(editor.guild_id, 41, "live", &["active"]);
    input.module_settings.clear();
    let active = plan(input.clone());
    assert!(active.event_routes.is_empty());
    let preview = preview_compiled_occurrence_edit(
        &active,
        42,
        editor,
        edit,
        &[allowed],
        |guild, group, id| {
            assert_eq!((guild, group, id), ("guild-a", "team-b", "first"));
            &attached
        },
    )
    .unwrap();
    assert_eq!(
        preview.slots,
        [Occurrence {
            start_at: now + hour * 25,
            end_at: None
        }]
    );

    let deny = |config: &CompiledRuntimeConfig, version, actor, access| {
        assert!(preview_compiled_occurrence_edit(
            config,
            version,
            actor,
            edit,
            &[access],
            |_, _, _| panic!("no read without current independent permission and entitlement")
        )
        .is_none());
    };
    deny(
        &active,
        42,
        editor,
        EditAccess {
            action_authorized: false,
            ..allowed
        },
    );
    deny(
        &active,
        42,
        editor,
        EditAccess {
            entitled: false,
            ..allowed
        },
    );
    deny(
        &active,
        42,
        Editor {
            user_id: "member",
            ..editor
        },
        allowed,
    );
    deny(&active, 43, editor, allowed);
    deny(
        &plan(rows("guild-b", 41, "live", &["active"])),
        42,
        editor,
        allowed,
    );
    input.current_runtime_config_version = Some(42);
    input.entitlements.retain(|row| row.module_id != "events");
    let locked = plan(input);
    assert_eq!(locked.version, 43);
    assert!(!locked.enabled_modules.is_empty());
    deny(&locked, 43, editor, allowed);
}
