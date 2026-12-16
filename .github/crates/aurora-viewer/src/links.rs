//! Project links shown on the login screen. Empty = not configured yet: the
//! button is shown disabled and nothing is fetched. The README header carries
//! the same Discord and website links: change them there too.
//!
//! DREAMZ (2026-12-15): DREAMZ has no website, Discord, wiki or public
//! repository yet, so these are empty rather than pointing at Aurora's.
//! Sending DREAMZ users to Aurora's site/issues/Discord would misdirect
//! support and imply endorsement. Fill each in when the DREAMZ equivalent
//! exists; every caller already treats empty as "pending link" (disabled
//! button / greyed menu item), so nothing breaks silently. Before any
//! public distribution the source link (GITHUB) must be set, or the source
//! must accompany the build another way (GPL-3.0).

/// Source code repository (GitHub page). Pending the DREAMZ repository.
pub const GITHUB: &str = "";
/// Issue template chooser, opened in the browser by "Report a bug" (login
/// screen, top bar, Help menu) and by the crash window. Pending DREAMZ repo.
pub const NEW_ISSUE: &str = "";
/// The project's wiki: Help menu. Pending a DREAMZ wiki; the in-viewer help
/// and grid knowledge base are unaffected.
pub const WIKI: &str = "";
/// Community Discord invite. Pending a DREAMZ Discord.
pub const DISCORD: &str = "";
/// Project website. Pending a DREAMZ site.
pub const WEBSITE: &str = "";
/// The privacy policy on the website (Preferences > Privacy > Your data).
/// Pending a DREAMZ privacy page; the button is disabled until then. (The
/// sign-up flow's Linden Lab privacy link is separate and unchanged.)
pub const PRIVACY_POLICY: &str = "";
/// News feed folder. Empty: the login screen shows only the news files
/// compiled into the viewer (`news/`), and fetches nothing. Set to the
/// DREAMZ repository's raw `news/` folder when it exists.
pub const NEWS_FEED: &str = "";
/// Files of the upstream source repository as GitHub serves them unrendered.
/// Internal only: it validates the `AURORA_NEWS_URL` developer override in
/// `ui/news.rs` so that variable cannot point the login screen at arbitrary
/// text. Not shown to users.
pub const RAW_FILES: &str = "https://raw.githubusercontent.com/Aurora-Viewer/Aurora-Viewer/";
