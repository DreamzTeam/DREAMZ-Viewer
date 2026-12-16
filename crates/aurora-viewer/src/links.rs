//! Project links shown on the login screen. Empty = not configured yet: the
//! button is shown disabled and nothing is fetched. The README header carries
//! the same Discord and website links: change them there too.
//!
//! DREAMZ (2026-12-16): the public DREAMZ repository exists
//! (DreamzTeam/DREAMZ-Viewer), so source, issue and privacy links point
//! there. DREAMZ still has no website, Discord or wiki, so those stay
//! empty rather than pointing at Aurora's: sending DREAMZ users to
//! Aurora's site/Discord would misdirect support and imply endorsement.
//! Every caller treats empty as "pending link" (disabled button / greyed
//! menu item), so nothing breaks silently.

/// Source code repository (GitHub page), GPL-3.0 corresponding source.
pub const GITHUB: &str = "https://github.com/DreamzTeam/DREAMZ-Viewer";
/// Issue tracker, opened in the browser by "Report a bug" (login screen,
/// top bar, Help menu) and by the crash window.
pub const NEW_ISSUE: &str = "https://github.com/DreamzTeam/DREAMZ-Viewer/issues/new/choose";
/// The project's wiki: Help menu. Pending a DREAMZ wiki; the in-viewer help
/// and grid knowledge base are unaffected.
pub const WIKI: &str = "";
/// Community Discord invite. Pending a DREAMZ Discord.
pub const DISCORD: &str = "";
/// Project website. Pending a DREAMZ site.
pub const WEBSITE: &str = "";
/// The privacy disclosure (Preferences > Privacy > Your data), kept in
/// the public repository. (The sign-up flow's Linden Lab privacy link is
/// separate and unchanged.)
pub const PRIVACY_POLICY: &str =
    "https://github.com/DreamzTeam/DREAMZ-Viewer/blob/main/PRIVACY.md";
/// News feed folder. Empty: the login screen shows only the news files
/// compiled into the viewer (`news/`), and fetches nothing. Set to the
/// DREAMZ repository's raw `news/` folder when it exists.
pub const NEWS_FEED: &str = "";
/// Files of the upstream source repository as GitHub serves them unrendered.
/// Internal only: it validates the `AURORA_NEWS_URL` developer override in
/// `ui/news.rs` so that variable cannot point the login screen at arbitrary
/// text. Not shown to users.
pub const RAW_FILES: &str = "https://raw.githubusercontent.com/Aurora-Viewer/Aurora-Viewer/";
