# DREAMZ Viewer

DREAMZ Viewer is a modified version of Aurora Viewer, modified starting
2026-12-15. It is not provided, endorsed, or supported by Linden Lab
(makers of Second Life) or by the Aurora Viewer team.

Aurora Viewer is free software under the GNU General Public License,
version 3 or later (see LICENSE and NOTICE.md, kept intact). DREAMZ Viewer
is distributed under the same license; its source must be published with
any distributed build, with all copyright and license notices preserved.

Phase 1 changes (2026-12-15): DREAMZ name/branding, crown-and-diamond
login emblem and luxury lounge login background derived from the owner's
own design reference, glossy black / electric blue / silver theme,
"Enter Your World" login button, "Your World. Your Vision." tagline,
best-graphics (Deluxe RT) default on strong dedicated GPUs, DREAMZ login
channel and user agent.

Phase 2 changes (2026-12-15): self-update disabled (DREAMZ can never update
itself into Aurora; manual downloads until a DREAMZ feed exists), release
artifacts renamed DREAMZ-Viewer-*, unsigned Windows build (no SignPath /
updater signing), login wordmark treatment + status bar, Aurora
website/wiki/Discord/issue/news links replaced with honest pending
placeholders until DREAMZ equivalents exist.

Phase 3 changes (2026-12-16, for the Second Life Third Party Viewer
Directory application): packaged executable renamed to DREAMZ-Viewer.exe
(package.ps1; internal crate names unchanged); Linux package desktop/icon
names fixed to dreamz-viewer; crash/bug report issue links repointed to
DreamzTeam/DREAMZ-Viewer and direct in-viewer submission disabled (the
upstream GitHub App belongs to Aurora; reports go through a browser draft
the user reviews and submits); source/issue/privacy links in the viewer
and README pointed at the public DreamzTeam repository; SUPPORT.md and
PRIVACY.md added and shipped in the package; release notes carry support
and privacy disclosures. Viewer login channel is "DREAMZ Viewer" and the
HTTP user agent is DREAMZViewer/<version> (unique identifier, not shared
with Aurora or Linden Lab viewers). No features were added that the
Third-Party Viewer Policy prohibits; DREAMZ changes are branding, theme,
graphics defaults and the disclosures above.

Phase 4 changes (2026-12-16, IMVU-style inventory preview): inventory
explorer starts new profiles in the Gallery picture-tile view; texture
items preview their own texture on their tile; entries can carry a
DREAMZ local picture (right-click: set from file, capture current look,
remove) stored only on the user's computer under the account folder
(inventory_thumbnails/<entry-uuid>.png, max 256 px), never uploaded.
Grid thumbnails, folder borrowed previews, search, categories and
wear-on-double-click are the existing Aurora inventory features.

Phase 5 changes (2026-12-16, login screen upgrade at the owner's request:
"plain", wanted a cute font and a little animation): Great Vibes script
(SIL OFL 1.1, license in crates/aurora-viewer/assets/fonts/
LICENSE-GreatVibes.txt) embedded for the login wordmark and tagline only,
silver "Dreamz" into electric-blue "Viewer" with a breathing blue glow;
twinkling diamond sparkles over the lounge background and around the
crown emblem; jeweled frame with diamond gems and breathing glow on the
login card. Animation is capped at about 20 fps, uses no textures or
per-frame heavy work, and freezes still under the Reduce animations
setting, so login and load-in stay fast. Background art, login fields,
remember/start-location, status pill and non-endorsement text unchanged.

Phase 6 changes (2026-12-16, branded Windows installer at the owner's
request — the plain zip setup was not her style): Inno Setup script in
packaging/windows with crown/diamond lounge wizard art, script wordmark,
glossy black / electric blue wizard, per-user install (no admin prompt),
desktop and Start menu shortcuts with the DREAMZ icon, uninstaller, and
an optional launch checkbox. The Release workflow builds
DREAMZ-Viewer-<tag>-windows-x64-setup.exe as an extra asset beside the
zip (installer failure never blocks the zip). Still unsigned, so
SmartScreen warns on first run (More info -> Run anyway); updates remain
manual downloads.
Phase 5 revised (2026-12-16, owner's screenshot feedback on .9: font not
cute enough, no visible animation, opaque background behind the
accounts, Enter Your World font plain): wordmark and tagline larger
Great Vibes script with stronger breathing glow and more twinkling
sparkles on the account-card screen; crown emblem bigger; login
background art rebuilt so the lounge scene runs behind the accounts
(no dark centre slab) and account cards are translucent glass the
background shows through, with breathing glow on every card and
jeweled gems on the selected one; "Enter Your World" buttons are
glossy electric-blue script pills with diamond gems on both account
cards, the Add-account form and the plain login form. Animation
still capped at about 20 fps and frozen still under Reduce
animations; fields and load-in unchanged.
