//! Test-only model for the proposed paid guild page. No route, module grant,
//! receipt mapping, session, upload or publication is created.
use std::time::SystemTime;
use tjarvis_auth::{
    evaluate_permission, PermissionDecisionContext, PermissionDecisionRequest, PermissionLevel,
    PermissionScope,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Scope<'a> {
    pub guild: &'a str,
    pub at: SystemTime,
}

/// Independently resolved for this paid capability. A plan label, Discord
/// role name or receipt for a different module cannot supply this decision.
#[derive(Clone, Copy)]
pub struct PageAccess<'a> {
    pub scope: Scope<'a>,
    pub enabled: bool,
    pub paid_page_entitled: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    Preview,
    Confirm,
}

#[derive(Clone, Copy)]
pub struct Admin<'a> {
    pub scope: Scope<'a>,
    pub authenticated_actor: &'a str,
    pub operation: Operation,
    pub permissions: &'a PermissionDecisionContext,
    pub page_operation_allowed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Welcome,
    Roles,
    Verify,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Logo,
    Banner,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Image<'a> {
    pub slot: Slot,
    pub key: &'a str,
    pub version: u64,
    pub alt: &'a str,
}

#[derive(Clone, Copy)]
pub struct MediaCheck<'a> {
    pub scope: Scope<'a>,
    pub image: Image<'a>,
    pub owned: bool,
    pub approved_for_public_use: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Draft<'a> {
    pub guild: &'a str,
    pub revision: u64,
    pub name: &'a str,
    pub welcome: &'a str,
    pub text: [u8; 3],
    pub background: [u8; 3],
    pub images: &'a [Image<'a>],
    pub steps: &'a [(Step, &'a str)],
    // Optional navigation widget. Targets can only be steps on this page.
    pub links: &'a [Step],
}

#[derive(Clone, Copy)]
pub struct Review<'a> {
    pub scope: Scope<'a>,
    pub draft: Draft<'a>,
    pub media: &'a [MediaCheck<'a>],
    pub links_approved: bool,
}

pub struct Preview<'a> {
    at: SystemTime,
    html: String,
    actor: &'a str,
    draft: Draft<'a>,
}

pub struct Confirmed<'a> {
    draft: Draft<'a>,
    at: SystemTime,
}

fn visible(value: &str) -> bool {
    // Spaces, zero-width marks, variation selectors and a BOM alone cannot
    // label an image or heading. Joiners within text remain intact.
    value.chars().any(|c| !c.is_whitespace() && !invisible(c))
        && !value.chars().any(|c| {
        c.is_control() || matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    })
}

fn invisible(c: char) -> bool {
    matches!(c, '\u{00ad}' | '\u{034f}' | '\u{180e}' | '\u{200b}'..='\u{200d}'
        | '\u{2060}'..='\u{2064}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{e0100}'..='\u{e01ef}')
}

fn identifier(value: &str) -> bool {
    visible(value)
        && !value.chars().any(|c| c.is_whitespace() || invisible(c))
        && !value.contains(['*', ':', '/', '<', '>', '@', ','])
}

fn luminance(rgb: [u8; 3]) -> f64 {
    let [r, g, b] = rgb.map(|part| {
        let channel = f64::from(part) / 255.0;
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn eligible(scope: Scope<'_>, grants: &[PageAccess<'_>]) -> bool {
    matches!(grants, [g] if identifier(scope.guild) && g.scope == scope && g.enabled && g.paid_page_entitled)
}

fn authorized(scope: Scope<'_>, actor: &str, operation: Operation, admins: &[Admin<'_>]) -> bool {
    let [admin] = admins else { return false };
    if admin.scope != scope
        || admin.operation != operation
        || !identifier(actor)
        || admin.authenticated_actor != actor
        || !admin.page_operation_allowed
    {
        return false;
    }
    let context = admin.permissions;
    if context
        .manual_grants
        .iter()
        .chain(&context.tjarvis_grants)
        .any(|g| g.granted_to != actor)
    {
        return false;
    }
    evaluate_permission(
        context,
        PermissionDecisionRequest {
            scope: PermissionScope::Guild,
            requested_level: PermissionLevel::Admin,
        },
    )
    .granted
}

impl Review<'_> {
    fn valid(&self, scope: Scope<'_>) -> bool {
        let d = self.draft;
        let fg = luminance(d.text);
        let bg = luminance(d.background);
        if self.scope != scope
            || d.guild != scope.guild
            || d.revision == 0
            || !visible(d.name)
            || !visible(d.welcome)
            || (fg.max(bg) + 0.05) / (fg.min(bg) + 0.05) < 4.5
            || d.images.len() != self.media.len()
            || d.images.len() > 2
            || (!d.links.is_empty() && !self.links_approved)
        {
            return false;
        }
        for (i, image) in d.images.iter().enumerate() {
            if !identifier(image.key)
                || image.version == 0
                || !visible(image.alt)
                || d.images[..i].iter().any(|prev| prev.slot == image.slot)
                || !self.media.iter().any(|m| {
                    m.scope == scope && m.image == *image && m.owned && m.approved_for_public_use
                })
            {
                return false;
            }
        }
        d.steps
            .iter()
            .enumerate()
            .all(|(i, (kind, copy))| visible(copy) && !d.steps[..i].iter().any(|(k, _)| k == kind))
            && d.links.iter().enumerate().all(|(i, kind)| {
                !d.links[..i].contains(kind) && d.steps.iter().any(|(k, _)| k == kind)
            })
    }
}

fn checked<'a>(
    scope: Scope<'_>,
    actor: &str,
    operation: Operation,
    grants: &[PageAccess<'_>],
    admins: &[Admin<'_>],
    lookup: impl FnOnce(Scope<'_>) -> Option<Review<'a>>,
) -> Option<Draft<'a>> {
    if !eligible(scope, grants) || !authorized(scope, actor, operation, admins) {
        return None;
    }
    let read = lookup(scope)?;
    read.valid(scope).then_some(read.draft)
}

/// Authorize before reading a private draft. The caller supplies None
/// unless a single current, complete read is available.
pub fn preview<'a>(
    scope: Scope<'_>,
    actor: &'a str,
    grants: &[PageAccess<'_>],
    admins: &[Admin<'_>],
    lookup: impl FnOnce(Scope<'_>) -> Option<Review<'a>>,
) -> Option<Preview<'a>> {
    let draft = checked(scope, actor, Operation::Preview, grants, admins, lookup)?;
    Some(Preview {
        at: scope.at,
        html: render(draft),
        actor,
        draft,
    })
}

impl<'a> Preview<'a> {
    pub fn html(&self) -> &str {
        &self.html
    }

    /// A separate explicit action needs its own current decision and an
    /// exact re-read, even if a revision number was reused.
    pub fn confirm(
        self,
        explicit: bool,
        scope: Scope<'_>,
        actor: &str,
        grants: &[PageAccess<'_>],
        admins: &[Admin<'_>],
        lookup: impl FnOnce(Scope<'_>) -> Option<Review<'a>>,
    ) -> Option<Confirmed<'a>> {
        if !explicit || scope.at < self.at || actor != self.actor || scope.guild != self.draft.guild
        {
            return None;
        }
        let current = checked(scope, actor, Operation::Confirm, grants, admins, lookup)?;
        (current == self.draft).then_some(Confirmed {
            draft: self.draft,
            at: scope.at,
        })
    }
}

/// The test supplies this separately from confirmation. Staged, deleted or
/// unpublished revisions must never appear in the current publication set.
pub struct Published<'a> {
    pub scope: Scope<'a>,
    pub confirmation: &'a Confirmed<'a>,
}

/// Simulate a public read with no access to editor, grant or private IDs.
/// Missing, stale, revoked, changed and ambiguous all withhold the page.
pub fn public_html<'a>(
    scope: Scope<'_>,
    grants: &[PageAccess<'_>],
    published: &[Published<'_>],
    lookup: impl FnOnce(Scope<'_>) -> Option<Review<'a>>,
) -> Option<String> {
    let [page] = published else { return None };
    let pinned = page.confirmation.draft;
    if !eligible(scope, grants)
        || page.scope != scope
        || scope.at < page.confirmation.at
        || pinned.guild != scope.guild
    {
        return None;
    }
    let current = lookup(scope)?;
    (current.valid(scope) && current.draft == pinned).then(|| render(pinned))
}

impl Step {
    fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Welcome => ("start", "Get started"),
            Self::Roles => ("roles", "Choose your roles"),
            Self::Verify => ("verify", "Verify membership"),
        }
    }
}

fn text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

// Only fixed fragments, decimal RGB components and escaped public text.
// Show the approved alternatives instead of resolving private asset keys.
fn render(draft: Draft<'_>) -> String {
    use std::fmt::Write;
    let [r, g, b] = draft.text;
    let [x, y, z] = draft.background;
    let name = text(draft.name);
    let mut html = format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<title>{name}</title><style>
body {{ margin:0; font:1rem/1.6 system-ui,sans-serif; color:rgb({r},{g},{b}); background:rgb({x},{y},{z}) }}
main {{ max-width:42rem; margin:auto; padding:clamp(1rem,5vw,3rem); overflow-wrap:anywhere }}
nav {{ display:flex; gap:.5rem 1.25rem; flex-wrap:wrap }}
a {{ display:flex; align-items:center; color:inherit; min-height:44px; min-width:44px }}
a:focus-visible {{ outline:3px solid currentColor; outline-offset:3px }}
h1,h2 {{ line-height:1.2 }} h2 {{ margin-block-start:1.5em }}
</style></head><body><main><h1 dir="auto">{name}</h1>"#
    );
    for image in draft.images {
        let label = match image.slot {
            Slot::Logo => "Logo",
            Slot::Banner => "Banner",
        };
        write!(
            html,
            "<p>{label} description · <bdi>{}</bdi></p>",
            text(image.alt)
        )
        .unwrap();
    }
    write!(html, r#"<p dir="auto">{}</p>"#, text(draft.welcome)).unwrap();
    if !draft.links.is_empty() {
        html.push_str(r#"<nav aria-label="On this page">"#);
        for link in draft.links {
            let (id, label) = link.label();
            write!(html, r##"<a href="#{id}">{label}</a>"##).unwrap();
        }
        html.push_str("</nav>");
    }
    for (kind, copy) in draft.steps {
        let (id, label) = kind.label();
        write!(
            html,
            r#"<h2 id="{id}" tabindex="-1">{label}</h2><p dir="auto">{}</p>"#,
            text(copy)
        )
        .unwrap();
    }
    html.push_str("</main></body></html>");
    html
}
