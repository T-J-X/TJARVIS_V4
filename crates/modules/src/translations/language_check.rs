//! Compare a selected route with one synthetic language inventory and its
//! test evidence. These diagnostics never establish access or delivery.
use super::{
    channel_preview::{map_preview, ChannelInventory, MeshRead, PreviewIssue},
    concrete_id,
    single_route::RoutePreview,
    valid_language_label, MeshTarget, MessageCreate,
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
    Mesh(MeshTarget<'a>),
}

/// Exact immutable planner output, including the original message, route
/// or mesh, endpoints, languages and any single-route display alias.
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
                    selection: Selection::Mesh(target),
                })
            },
        )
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
        if self.context != current {
            return DirectionStatus::Refresh;
        }
        let (source, target) = match self.selection {
            Selection::Route(preview) => (
                preview.route().source_language,
                preview.route().target_language,
            ),
            Selection::Mesh(edge) => (Some(edge.source_language), edge.target_language),
        };
        let Some(source) = source.filter(|label| explicit_label(label)) else {
            return DirectionStatus::SourceUnconfirmed;
        };
        let Some(index) =
            inventory.filter(|read| read.context == current && explicit_label(target))
        else {
            return DirectionStatus::Refresh;
        };
        if !index.pairs.contains(&(source, target)) {
            return DirectionStatus::NotListed;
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
