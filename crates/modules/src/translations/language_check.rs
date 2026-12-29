//! Compare a selected route with one synthetic language inventory and its
//! test evidence. These diagnostics never establish access or delivery.
use super::{
    channel_preview::{map_preview, ChannelInventory, MeshRead, PreviewIssue},
    concrete_id,
    replies::ReplyPreview,
    single_route::{DisplayMode, RoutePreview},
    valid_language_label, MeshTarget, MessageCreate, MessageMapping,
};
use std::{collections::BTreeSet, fmt, time::SystemTime};

/// Independently trusted context of a single local inspection. Use opaque,
/// non-secret references, never endpoint addresses or text. Replace the
/// draft reference on every edit, undo, new input or test attempt. Replace
/// the provider reference when its configuration changes. No durable
/// identity, expiry policy or persisted result is defined here.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CheckContext<'a> {
    pub guild_id: &'a str,
    pub provider_ref: &'a str,
    pub draft_ref: &'a str,
    pub as_of: SystemTime,
}

impl CheckContext<'_> {
    fn valid(self) -> bool {
        [self.guild_id, self.provider_ref, self.draft_ref]
            .into_iter()
            .all(concrete_id)
    }
}

#[derive(Clone, Copy)]
pub struct ReportedDirection<'a> {
    pub context: CheckContext<'a>,
    pub source: &'a str,
    pub target: &'a str,
}

pub struct LanguageInventory<'a> {
    context: CheckContext<'a>,
    pairs: BTreeSet<(&'a str, &'a str)>,
}

fn explicit_label(value: &str) -> bool {
    valid_language_label(value) && !value.eq_ignore_ascii_case("auto")
}

impl<'a> LanguageInventory<'a> {
    /// Supply only a complete discovery result from the selected provider.
    /// On failure or a partial response pass None to the diagnostic. Do not
    /// infer support from a display list, a reverse route or a third language.
    pub fn from_complete(
        context: CheckContext<'a>,
        rows: &[ReportedDirection<'a>],
    ) -> Option<Self> {
        if !context.valid() || rows.is_empty() {
            return None;
        }
        let mut pairs = BTreeSet::new();
        for row in rows {
            if row.context != context
                || !explicit_label(row.source)
                || !explicit_label(row.target)
                || !pairs.insert((row.source, row.target))
            {
                return None;
            }
        }
        Some(Self { context, pairs })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Selection<'a> {
    Route(RoutePreview<'a>),
    Detected(RoutePreview<'a>, &'a str),
    Mesh(MeshTarget<'a>, Option<DisplayMode<'a>>),
}

/// Exact immutable planner output, including the original message, route
/// or mesh, endpoints, languages and any chosen display mode and alias.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct LanguageCheck<'a> {
    context: CheckContext<'a>,
    selection: Selection<'a>,
}

impl fmt::Debug for LanguageCheck<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LanguageCheck([redacted])")
    }
}

/// A caller-confirmed source for one unresolved single-route preview.
/// Only carry the label and original check. No text or provider response.
#[derive(Clone, Copy)]
pub struct SourceObservation<'a> {
    pub check: LanguageCheck<'a>,
    pub source: &'a str,
}

#[derive(Clone, Copy)]
pub struct TestObservation<'a> {
    pub check: LanguageCheck<'a>,
    pub passed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestState {
    NotTested,
    Refresh,
    Passed,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectionStatus {
    Refresh,
    SourceUnconfirmed,
    NotListed,
    Listed(TestState),
}

impl<'a> LanguageCheck<'a> {
    /// Use a fresh result of preview_single_routes after checking caller
    /// access, source origin and channel ownership for this exact draft.
    pub fn for_route(context: CheckContext<'a>, route: RoutePreview<'a>) -> Option<Self> {
        (context.valid() && route.route().guild_id == context.guild_id).then_some(Self {
            context,
            selection: Selection::Route(route),
        })
    }

    /// Attach one unambiguous source observation to this exact original
    /// and draft. Neither a missing label nor an auto marker is evidence
    /// by itself. Supply None for partial, ambiguous or failed detection.
    ///
    /// The new check keeps the original route and the detected label.
    /// It cannot substitute for an explicit route, override a configured
    /// source or prove the reverse direction. Rebuild on every attempt.
    pub fn with_detected_source(
        self,
        current: CheckContext<'_>,
        observations: Option<&[SourceObservation<'a>]>,
    ) -> Option<Self> {
        let Selection::Route(original) = self.selection else {
            return None;
        };
        let [report] = observations? else {
            return None;
        };
        let route = original.route();
        if current != self.context
            || report.check != self
            || route
                .source_language
                .is_some_and(|source| !source.eq_ignore_ascii_case("auto"))
            || !explicit_label(route.target_language)
            || !explicit_label(report.source)
        {
            return None;
        }
        Some(Self {
            context: self.context,
            selection: Selection::Detected(original, report.source),
        })
    }

    /// One entry per mesh node in the saved order. Only current visible
    /// candidates get a check. Blocked messages retain their original error.
    pub fn for_mesh(
        context: CheckContext<'a>,
        source: MessageCreate<'a>,
        message_content_confirmed: bool,
        mesh: Option<MeshRead<'a>>,
        channels: Option<ChannelInventory<'_>>,
    ) -> Result<Vec<Option<Self>>, PreviewIssue> {
        if !context.valid() {
            return Err(PreviewIssue::RefreshMesh);
        }
        map_preview(
            context.guild_id,
            context.as_of,
            source,
            message_content_confirmed,
            mesh,
            channels,
            |_, target| {
                target.map(|target| Self {
                    context,
                    selection: Selection::Mesh(target, None),
                })
            },
        )
    }

    /// Bind a display choice to one visible, unformatted mesh candidate.
    /// The caller has already checked access and selected a fresh draft.
    /// Require a current language direction before consulting the alias
    /// manager. The callback must confirm one unique, enabled alias for
    /// this guild, module and destination. A match never grants a send.
    pub fn with_mesh_display(
        self,
        current: CheckContext<'_>,
        inventory: Option<&LanguageInventory<'_>>,
        display: DisplayMode<'a>,
        matches_delivery_scope: impl FnOnce(&str, &str, &str, &str) -> bool,
    ) -> Option<Self> {
        let Selection::Mesh(target, None) = self.selection else {
            return None;
        };
        self.require_direction(current, inventory).ok()?;
        if let DisplayMode::WebhookNative { alias_id } = display {
            if !concrete_id(alias_id)
                || !matches_delivery_scope(
                    self.context.guild_id,
                    alias_id,
                    "translations-and-language-mesh",
                    target.target_channel_id,
                )
            {
                return None;
            }
        }
        Some(Self {
            context: self.context,
            selection: Selection::Mesh(target, Some(display)),
        })
    }

    /// Compare a mirrored parent only after verifying the same reply,
    /// destination, observation instant and display choice. Supply fresh
    /// independent reply authority and mapping evidence on every attempt.
    /// None withholds the comparison. Some(false) means the approved
    /// display is valid but the supplied parent address does not match.
    /// Neither result authorizes posting or an unthreaded fallback.
    pub fn compare_mesh_reply(
        self,
        current: CheckContext<'_>,
        inventory: Option<&LanguageInventory<'_>>,
        display: DisplayMode<'a>,
        reply: &ReplyPreview<'_>,
        parent_copy: MessageMapping<'_>,
        matches_delivery_scope: impl FnOnce(&str, &str, &str, &str) -> bool,
    ) -> Option<bool> {
        let Selection::Mesh(target, None) = self.selection else {
            return None;
        };
        if !reply.bound_to(current.as_of, target) {
            return None;
        }
        self.with_mesh_display(current, inventory, display, matches_delivery_scope)?;
        Some(reply.matches(target, parent_copy))
    }

    // Discovery and test evidence are independent. A display preview
    // checks the pair without making a claim about past observations.
    fn require_direction(
        self,
        current: CheckContext<'_>,
        inventory: Option<&LanguageInventory<'_>>,
    ) -> Result<(), DirectionStatus> {
        if self.context != current {
            return Err(DirectionStatus::Refresh);
        }
        let (source, target) = match self.selection {
            Selection::Route(preview) => (
                preview.route().source_language,
                preview.route().target_language,
            ),
            Selection::Detected(preview, source) => (Some(source), preview.route().target_language),
            Selection::Mesh(edge, _) => (Some(edge.source_language), edge.target_language),
        };
        let Some(source) = source.filter(|label| explicit_label(label)) else {
            return Err(DirectionStatus::SourceUnconfirmed);
        };
        let Some(index) =
            inventory.filter(|read| read.context == current && explicit_label(target))
        else {
            return Err(DirectionStatus::Refresh);
        };
        if !index.pairs.contains(&(source, target)) {
            return Err(DirectionStatus::NotListed);
        }
        Ok(())
    }

    /// Compare two independently checked single routes in one draft. Use
    /// separate originals and the same complete channel, route, alias and
    /// mapping reads. Neither direction authorizes or creates the other.
    ///
    /// A match returns the outward and return diagnostics, in that order.
    /// None means the selections cannot describe the same channel pair.
    /// This is not a persisted bidirectional route or a delivery decision.
    pub fn compare_return(
        self,
        back: Self,
        current: CheckContext<'_>,
        inventory: Option<&LanguageInventory<'_>>,
        outward_results: Option<&[TestObservation<'_>]>,
        return_results: Option<&[TestObservation<'_>]>,
    ) -> Option<[DirectionStatus; 2]> {
        let (Selection::Route(outward), Selection::Route(inward)) =
            (self.selection, back.selection)
        else {
            return None;
        };
        let (a, b) = (outward.route(), inward.route());
        if self.context != current
            || back.context != current
            || a.route_id == b.route_id
            || outward.source_message_id() == inward.source_message_id()
            || a.source_channel_id != b.target_channel_id
            || a.target_channel_id != b.source_channel_id
            || a.source_language != Some(b.target_language)
            || b.source_language != Some(a.target_language)
            || !explicit_label(a.target_language)
            || !explicit_label(b.target_language)
        {
            return None;
        }
        // An exact native alias cannot point to two different channels.
        if matches!((a.display, b.display),
            (DisplayMode::WebhookNative { alias_id: left },
             DisplayMode::WebhookNative { alias_id: right }) if left == right)
        {
            return None;
        }
        Some([
            self.diagnose(current, inventory, outward_results),
            back.diagnose(current, inventory, return_results),
        ])
    }

    /// Rebuild the selection before comparing an observation. Supply only
    /// the results for this specific check. A confirmed empty set means no
    /// test ran. Missing, superseded or ambiguous evidence needs a refresh.
    pub fn diagnose(
        self,
        current: CheckContext<'_>,
        inventory: Option<&LanguageInventory<'_>>,
        observations: Option<&[TestObservation<'_>]>,
    ) -> DirectionStatus {
        if let Err(status) = self.require_direction(current, inventory) {
            return status;
        }
        DirectionStatus::Listed(match observations {
            Some([]) => TestState::NotTested,
            Some([row]) if row.check == self => {
                if row.passed {
                    TestState::Passed
                } else {
                    TestState::Failed
                }
            }
            _ => TestState::Refresh,
        })
    }
}
