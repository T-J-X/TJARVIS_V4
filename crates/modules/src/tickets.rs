//! Offline ticket checks for panel intake, selected forms and staff actions.

pub mod claim;
pub mod close;
pub mod forms;

use std::fmt;

/// Current panel settings resolved by the caller in the trusted guild.
#[derive(Clone, Copy)]
pub struct TicketPanel<'a> {
    pub guild_id: &'a str,
    pub panel_id: &'a str,
    pub enabled: bool,
}

/// Identifiers from an authenticated panel interaction. The interaction ID
/// comes from Discord's interaction payload, independently of gateway sequence.
#[derive(Clone, Copy)]
pub struct TicketInteraction<'a> {
    pub guild_id: &'a str,
    pub panel_id: &'a str,
    pub opener_user_id: &'a str,
    pub interaction_id: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntakeError {
    InvalidIdentifier,
    ScopeMismatch,
    PanelDisabled,
}

/// Both keys contain identifiers. Keep their raw values out of logs.
#[derive(PartialEq, Eq)]
pub struct IntakeKeys {
    interaction: String,
    creation: String,
}

impl IntakeKeys {
    /// Global interaction key from the Discord command versioning contract.
    pub fn interaction_key(&self) -> &str {
        &self.interaction
    }

    /// Ticket creation key scoped to the guild, panel, opener and interaction.
    pub fn creation_key(&self) -> &str {
        &self.creation
    }
}

impl fmt::Debug for IntakeKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IntakeKeys([redacted])")
    }
}

/// Check the panel binding and derive both keys without reserving either.
///
/// The caller must establish the trusted guild independently, authenticate
/// the opener, verify the signed component and its source, and check roles,
/// entitlements and bot capabilities first. The caller remains responsible
/// for duplicate handling and rate limits before any side effect.
pub fn preflight_intake(
    trusted_guild_id: &str,
    panel: TicketPanel<'_>,
    request: TicketInteraction<'_>,
) -> Result<IntakeKeys, IntakeError> {
    validate_binding(trusted_guild_id, panel, request)?;
    let TicketInteraction {
        guild_id,
        panel_id,
        opener_user_id,
        interaction_id,
    } = request;

    Ok(IntakeKeys {
        interaction: format!("interaction:{interaction_id}"),
        creation: format!("ticket:create:{guild_id}:{panel_id}:{opener_user_id}:{interaction_id}"),
    })
}

fn validate_binding(
    trusted_guild_id: &str,
    panel: TicketPanel<'_>,
    request: TicketInteraction<'_>,
) -> Result<(), IntakeError> {
    if ![
        trusted_guild_id,
        panel.guild_id,
        panel.panel_id,
        request.guild_id,
        request.panel_id,
        request.opener_user_id,
        request.interaction_id,
    ]
    .into_iter()
    .all(crate::valid_key_segment)
    {
        return Err(IntakeError::InvalidIdentifier);
    }
    if panel.guild_id != trusted_guild_id
        || request.guild_id != trusted_guild_id
        || panel.panel_id != request.panel_id
    {
        return Err(IntakeError::ScopeMismatch);
    }
    if !panel.enabled {
        return Err(IntakeError::PanelDisabled);
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const PANEL: TicketPanel<'static> = TicketPanel {
        guild_id: "guild-A",
        panel_id: "panel-B",
        enabled: true,
    };
    const REQUEST: TicketInteraction<'static> = TicketInteraction {
        guild_id: PANEL.guild_id,
        panel_id: PANEL.panel_id,
        opener_user_id: "user-C",
        interaction_id: "00042",
    };

    #[test]
    fn replay_preserves_both_keys_and_a_new_interaction_changes_both() {
        let keys = preflight_intake(PANEL.guild_id, PANEL, REQUEST).unwrap();
        assert_eq!(keys.interaction_key(), "interaction:00042");
        assert_eq!(
            keys.creation_key(),
            "ticket:create:guild-A:panel-B:user-C:00042"
        );
        assert_eq!(
            preflight_intake(PANEL.guild_id, PANEL, REQUEST).unwrap(),
            keys
        );

        let next = TicketInteraction {
            interaction_id: "42",
            ..REQUEST
        };
        let other = preflight_intake(PANEL.guild_id, PANEL, next).unwrap();
        assert_ne!(keys.interaction_key(), other.interaction_key());
        assert_ne!(keys.creation_key(), other.creation_key());
    }

    #[test]
    fn changing_the_opener_panel_or_guild_cannot_change_the_global_interaction_key() {
        let keys = preflight_intake(PANEL.guild_id, PANEL, REQUEST).unwrap();
        for (guild_id, panel_id, opener_user_id) in [
            ("guild-Z", PANEL.panel_id, REQUEST.opener_user_id),
            (PANEL.guild_id, "panel-Z", REQUEST.opener_user_id),
            (PANEL.guild_id, PANEL.panel_id, "user-Z"),
        ] {
            let panel = TicketPanel {
                guild_id,
                panel_id,
                ..PANEL
            };
            let request = TicketInteraction {
                guild_id,
                panel_id,
                opener_user_id,
                ..REQUEST
            };
            let other = preflight_intake(guild_id, panel, request).unwrap();
            assert_eq!(keys.interaction_key(), other.interaction_key());
            assert_ne!(keys.creation_key(), other.creation_key());
        }
    }

    #[test]
    fn requires_an_exact_binding_before_checking_panel_state() {
        let guild = PANEL.guild_id;
        let foreign_panel = TicketPanel {
            guild_id: "guild-a",
            ..PANEL
        };
        let foreign_request = TicketInteraction {
            guild_id: "guild-a",
            ..REQUEST
        };
        let wrong_panel = TicketInteraction {
            panel_id: "panel-b",
            ..REQUEST
        };
        let disabled = TicketPanel {
            enabled: false,
            ..PANEL
        };
        for (panel, request) in [
            (foreign_panel, REQUEST),
            (PANEL, foreign_request),
            (foreign_panel, foreign_request),
            (PANEL, wrong_panel),
            (disabled, wrong_panel),
        ] {
            assert_eq!(
                preflight_intake(guild, panel, request),
                Err(IntakeError::ScopeMismatch)
            );
        }
        assert_eq!(
            preflight_intake(guild, disabled, REQUEST),
            Err(IntakeError::PanelDisabled)
        );
    }

    #[test]
    fn matching_invalid_segments_are_still_rejected() {
        for bad in [
            "", " padded", "end ", "a b", "a:b", "x\0y", "x\u{7f}", "x\u{a0}y", "x\ny",
        ] {
            for (guild_id, panel_id, opener_user_id, interaction_id) in [
                (bad, "panel", "user", "interaction"),
                ("guild", bad, "user", "interaction"),
                ("guild", "panel", bad, "interaction"),
                ("guild", "panel", "user", bad),
            ] {
                let panel = TicketPanel {
                    guild_id,
                    panel_id,
                    ..PANEL
                };
                let request = TicketInteraction {
                    guild_id,
                    panel_id,
                    opener_user_id,
                    interaction_id,
                };
                assert_eq!(
                    preflight_intake(guild_id, panel, request),
                    Err(IntakeError::InvalidIdentifier)
                );
            }
        }
    }

    #[test]
    fn debug_output_redacts_the_entire_key_pair() {
        let keys = preflight_intake(PANEL.guild_id, PANEL, REQUEST).unwrap();
        assert_eq!(format!("{keys:?}"), "IntakeKeys([redacted])");
        assert_eq!(format!("{keys:#?}"), "IntakeKeys([redacted])");
    }
}
