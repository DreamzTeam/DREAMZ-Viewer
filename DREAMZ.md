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

Phase 7 changes (2026-12-16, owner spotted `aurora-install.json` in the
downloaded folder): the package manifest is now `dreamz-install.json`
in the zip and the installed folder. The updater and macOS packaging
still read the pre-rename `aurora-install.json`, and an update over an
old install removes it, so existing installs keep working. The
updater's package-entry list also now names the files DREAMZ actually
ships (DREAMZ.md, SUPPORT.md, PRIVACY.md, dreamz-viewer.desktop/.svg
on Linux), with the old aurora-* names kept for cleanup of old
installs. Internal crate/binary names remain aurora-* (not shipped as
filenames), as do the macOS bundle executable and bundle identifier.

## Phase 7 — user-visible Aurora cleanup + install manifest rename (.11)
- Loading screen brand, About hero, update window, crash window/summary,
  system notifications, URL-handler friendly name, media user-agent,
  snapshot/recording folders and file prefixes, monitor/dev-toolbox labels,
  clipboard image names, export tool name: now DREAMZ/DREAMZ Viewer.
- All 17 locale catalogues: user-visible "Aurora" in message values renamed
  to DREAMZ (keys unchanged); aurora-viewer.org links point to the DREAMZ
  GitHub repo; aurora-viewer.exe mentions say DREAMZ-Viewer.exe.
- Texture library folder "DREAMZ Library", saved-interfaces folder
  "DREAMZ Interfaces" (under the existing #Aurora brand folder).
- macOS: CFBundleDisplayName/CFBundleName DREAMZ Viewer, icon DREAMZ.icns,
  microphone text DREAMZ Viewer (bundle identifier/executable unchanged).
- Install manifest renamed aurora-install.json -> dreamz-install.json
  (old name still read for upgrades; installer removes the old file).
- Kept for attribution/compliance: "modified version of Aurora Viewer"
  disclosures (About, installer welcome, release notes, news), LICENSE,
  NOTICE.md, TRADEMARKS.md, source copyright headers.
- Inventory brand folder is now #DREAMZ: an existing #Aurora folder is
  renamed in place at login (same folder id, contents untouched; if both
  exist #DREAMZ wins and #Aurora is left alone). AO folder DREAMZ AO and
  bridge folder DREAMZ Bridge likewise, with the old names still read.
- Inventory always opens as one pane (saved dual-panel layout is not
  restored); the columns button in the inventory status bar reopens the
  second pane for the session.
- Kept as existing user-data/protocol names: Aurora Bridge worn-object
  name, AURORA_* environment
  variables, internal crate/module names, settings/cache folder identity
  (renaming would lose accounts/settings), media/ffmpeg pack file names
  downloaded from upstream releases (disclosed in PRIVACY.md).
- Inventory design: single pane, folder setup kept (sidebar/breadcrumbs),
  items show as Gallery image tiles by default; existing profiles migrate
  to Gallery once, then keep the chosen view (view menu in the inventory
  toolbar switches back to List any time). Tile view shows picture + name
  only (no Type/Rights/Modified columns) with wider tile spacing.
- AFK idle (GTA-style): on by default after 5 minutes without keyboard or
  mouse (Preferences > Chat > Away: "AFK idle animation" toggle and
  "Start AFK idle after" slider). The avatar shows Away, plays the away
  animation, and keeps idling: stock stand variants keep shifting every
  8-20 s, or the user's own AO stands keep cycling when their AO is on.
  Any key, click, wheel or movement snaps straight back. Custom idle
  poses (checking nails, fixing hair) need animation assets; the user's
  AO stands are the pose source until DREAMZ ships its own.
- DREAMZ profile themes (MySpace-style): Edit profile > DREAMZ profile
  theme card — six animated themes (Blue Roses, Pink Glitter, Gold Luxe,
  Purple Haze, Mint Fresh, Red Carpet) or Classic, animated sparkles,
  script name, sticker badge (crown/diamond/rose/star/heart/butterfly)
  and a scrolling marquee status. The choice is stored as one small
  marker line in the profile About text, so other DREAMZ users see the
  animated theme with no server involved; DREAMZ hides the marker from
  the About it draws, other viewers show it as one plain text line.
  Animation honours Reduce animations. Picks already show as the
  picture-card grid ("top friends" style) on the profile tab.
- Toolbar labels + camera POV presets: toolbar buttons show a small icon
  with tiny compact wording under it by default (Preferences > Appearance
  > Toolbar labels; right-click a bar to choose icons only per bar).
  Camera views Front / Side / Back / Shoulder / Close-up / Full body /
  Selfie in Camera Controls and the top-bar camera menu, Alt+1..Alt+7.
  While AFK idle is away, the camera slowly orbits the avatar
  (cinematic idle shot) and stops the moment there is any input.
- DREAMZ viewer themes/skins: Preferences > Appearance > Skin >
  "DREAMZ themes" preview cards — DREAMZ Royal (default glossy black /
  electric blue / diamond), Blue Roses, Diamond Ice, Midnight Velvet,
  Pink Dreamz. Tap applies live (panels, bars, toolbar, buttons, chat
  follow the palette), persists with the profile settings, contrast
  guard still applies; manual accent/surface/text picks below make a
  custom colour set. Top-left main menu reads "DREAMZ menu" and the
  window title "DREAMZ Viewer <version>" (Aurora cleanup).
- New DREAMZ logo (Kela-approved): round glossy badge, crowned electric-blue
  diamond, diamond butterflies, blue roses, iced script Dreamz with the Z;
  transparent round corners, taskbar/desktop/installer icon.
- Creator highlight: right-clicked attachments/objects glow with a
  strong outline + tint (no item name shown) so detach/edit targets
  are clear; selection outline and face halo hide
  while dragging to move/rotate/stretch and return on release
  (Preferences > Build > Editing > Creator highlight, on by default).
- Background / notifications / auto-accept / phone chat: clicking away
  from DREAMZ no longer slows the world (the 15 fps unfocused cap is off
  by default; Preferences > Graphics > "Limit when unfocused" still
  offers a lower rate for saving power). Notification cards are compact
  corner toasts (300 px center / 280 px legacy, at most three stacked,
  info folds after ~4.5 s, offers after ~9-15 s, hover pauses, everything
  waits in the bell). Offered inventory is accepted automatically by
  default with one small "Inventory received" toast (Preferences >
  Inventory can turn it off; RLVa special offers still ask). Group
  invitations auto-accept only when free (on by default since .23; a
  membership fee always asks, L$ is never paid automatically).
  Conversations default to the DREAMZ phone style: conversation column,
  pinned people at the top (right-click a conversation to pin/unpin,
  kept in settings), iMessage-style bubbles; Aurora/Compact/Legacy
  styles remain in Preferences > DREAMZ > Windows.
- Animated logo-style background: login and loading backdrop art replaced
  (lounge removed) with crown, diamond butterflies and blue roses around
  a dark centre; diamonds fall like rain, sparkles twinkle and
  butterflies fly across both screens (~20 fps clock, still frame under
  Reduce animations).
- DREAMZ loading / teleport screen: no more Aurora line of light along
  the bottom. The animated diamond background stays visible behind a centred round
  butterfly logo with breathing glow and jewel rings, twinkling diamond
  sparkles, butterflies fluttering around the logo, Great Vibes script
  "Dreamz Viewer" and tagline, the place name, and progress as a
  jeweled bar whose 21 diamond gems light up as it fills (percent and
  stage on one line under it, place facts as centred chips, map tile
  in a jewel frame bottom right). Animation capped at ~20 fps and
  frozen to a still lit frame under Reduce animations, so the fast
  load-in is unchanged.

- Inventory: folders like Aurora in ONE window (dual panel off and not
  restored); Gallery picture tiles by default with one-time migration for
  existing profiles; folder tiles borrow item pictures, item tiles show
  grid/local/texture pictures with name under; one plain click opens a
  folder into its picture tiles in the same window.
- Inventory split fix (.12): existing profiles migrate once
  (`dreamz_single_gallery_migrated`) to ONE normal Aurora folder-list
  window (classic inventory, List view, no split, no forced Gallery);
  per-folder views and stuck filters/search cleared (a "Filters 1"
  state forced "No results"), window resized out of its split width.
  Picture dress-up is the separate DREAMZ Closet section with its own
  hanger toolbar icon: Gallery picture tiles, click a folder to see
  its items as pictures; normal Inventory stays the folder list.

- Profile animation styles (sparkles, falling diamonds, butterflies, hearts, stars, rose petals, glitter rain, bubbles) via anim= marker; embedded Noto Sans Math/Symbols/Symbols2 fallback so cute unicode fonts no longer render as X boxes.
- DREAMZ Closet dress-up (Appearance tab): separate section from classic
  folder Inventory; category chips (Outfits picture gallery, Hair, Tops,
  Bottoms, Shoes, Accessories, Tattoos, Worn with take-off), tap item to
  wear, camera chips (Full Body/Front/Side/Back/Close-up/Selfie) to see
  and rotate herself, Surprise me random outfit, Save this look.
- Conversations phone fix (.12): existing profiles switch once to
  DREAMZ phone style (settings v55, any prior style); pinned-people row
  always visible in phone style (recent people until pins are set, with
  right-click-to-pin hint), big round iMessage bubbles.

- Object view non-blocking (2026-12-16, revised .18): Object view stays
  on across focus clicks until toggled off; Escape or a movement key
  leaves it; Build/edit tools win over it so objects can still be
  selected/moved. (It was one-shot until .18 -- see below.)

- Nearby chat contained (.12): floating preview defaults to 8 rows / 10 s (settings v56 migrates the former 40/20 defaults once), hard-capped at 35% of screen height, exact repeats collapsed and one sender floods at most 3 preview lines; full text stays in the Nearby panel. Sliders in Preferences > Chat still resize/hide it (0 = off).
  Bubbles are rounder (22px corners, soft tail, more padding); every
  conversation row carries a visible pin button (filled when pinned)
  as well as right-click Pin / unpin.

- Camera controls panel resizable (2026-12-16): drag its left/right
  edges or any corner to resize (252–640 px wide); height follows
  content, Front/Side/Back/Full Body view chips wrap, joysticks grow
  with the width, chosen width persists with the window layout. Same
  for Classic camera/movement windows and Camera Position panel.

- No-popups notifications (default ON, Preferences › Chat › "No popups"
  to turn popups back on): group notices, group invites, group messages
  and conversation messages never pop up top-right in either
  notification style; they wait behind a flashing numbered badge
  (iMessage-style pulse) on the Conversations icon, the new
  Groups & Notices toolbar icon, and the bell. Clicking Groups &
  Notices opens the notification list on its Groups & Notices tab
  (also a tab beside To do / History). Group messages are kept listed
  for the badge even with group-chat popups off. Script dialogs,
  text boxes, permission questions and other offers awaiting an
  answer still show.

- Male/guy themes (.12): Preferences > Appearance > Skin picker grouped
  Signature / For Her / For Him. For Him adds Carbon Black (black/red),
  Midnight Steel, Royal King (black/gold), Cyber Blue, Army Olive and
  Crimson Night, so males are not left with only girly skins. MySpace
  profile themes get the same six For Him options (grouped picker) plus
  swords/fire/shield/skull badges.

- Click-to-buy quick actions (.12, on by default; Preferences > Layout >
  Hover tips > "Quick Buy / Pay / Touch / Sit buttons"): resting the
  cursor on an interactive object shows a small pill by the pointer —
  Buy with its L$ price on for-sale objects, Pay, Touch, Sit where the
  object is meant for sitting — so buying needs no right-click menu.
  One click on Buy opens the usual buy confirmation; L$ is never paid
  automatically. Clicking the object itself still touches its script.

- No pause/blur when clicking away (.12): the busy-card pause
  (`background_gpu_pause`, which stopped drawing and blurred/darkened
  the world when another program kept the card busy) is now OFF by
  default, settings v57 turns it and the unfocused frame cap off once
  for existing profiles, and even turned back on it never blurs or
  darkens the world (small notice only). A visible window clicked away
  from also keeps its textures sharp indefinitely (no Legacy
  TextureDiscardBackgroundedTime minute); minimised/gaming-mode texture
  release and the past-VRAM-budget safety pause stay. Switches:
  Preferences > Graphics > "Pause the Render when the card is
  overloaded" and "Limit when unfocused".

- Loading screen layout (.13): the place being loaded (last location
  on login, destination on teleport) sits in a glass card at the top
  over the cute backdrop art, with its fact chips; the butterfly logo
  and script wordmark are smaller in the centre; progress moved to a
  wide glass strip along the bottom — where Aurora put its line of
  light, DREAMZ puts a row of diamonds (more gems on the wider track)
  that light up as loading fills, with the percent/stage line inside
  the strip. Map tile moved above the strip. Same ~20 fps animation
  cap and Reduce-animations still frame, so load-in stays fast.

- Installer contrast fix (.13): the setup wizard painted its pages
  near-black but only recoloured the headings, so checkbox/task
  labels, licence/info text and folder fields stayed default black
  on black -- check marks visible, the words invisible. The wizard
  now walks every control and sets white/silver text on the dark
  surfaces (buttons keep their light native face with black text),
  so every direction and option is readable on every setup page.

- Toolbar catalogue categories (.13): the Closet (hanger) and
  Groups & Notices buttons were missing from the Customize Interface
  category match, so they fell into Custom and were hard to find.
  Closet now sits in Main > Avatar (beside Appearance) and
  Groups & Notices in Main > Communication, so both are one section
  away when adding them to a toolbar.

- Auto-update (.13): the viewer checks DreamzTeam/DREAMZ-Viewer GitHub
  releases at launch and at the Preferences interval (mode/interval/
  channel in Preferences > Language and updates; manual "Check for
  updates" on the login screen and menu), never Aurora's feed — feed
  URLs are pinned to the DREAMZ repo. `-dreamz.N` releases are accepted
  on both channels and ordered by number. A newer release shows the
  💎 update notice/window; Update downloads the Windows setup.exe
  (Linux: tar.gz in place), verifies size + SHA-256 against the
  release's `.sha256` sidecar (a `.sig`, if ever present, must verify;
  DREAMZ has no signing key yet, so the checksum rides on HTTPS to
  GitHub), and the installer launches only on the user's Install
  confirm, after which the viewer closes. No silent or forced install:
  an unsigned update policy is ignored, so no release can block
  sign-in. Automatic mode (opt-in) downloads in the background but
  still waits for the Install click. Privacy note in PRIVACY.md.

- No click-off pause, take two (.13): .12 still paused when Kela
  clicked to her browser. Three remaining paths fixed: (1) the
  busy-pause switch followed the newest change in any viewer window,
  so an older viewer still running could switch it back on after the
  v57 migration -- following ON is gone (OFF still follows), and
  settings v58 turns both switches off once more; (2) the
  past-VRAM-budget pause/drop-all-textures ignored the switch and
  paused a merely unfocused visible window -- now only
  minimised/gaming-mode, pressure steps handle visible load;
  (3) busy-pause, background frame cap, instance throttle and frame
  generation all keyed off focus alone -- now they require the
  window to be minimised/occluded, so a visible unfocused viewer
  keeps drawing at full rate.

- Closet auto-pictures (.13): most items carry no assigned thumbnail,
  so Closet/gallery tiles showed names over blank tiles. Tiles now
  auto-borrow a picture with no manual step: a folder shows the best
  picture inside it (vendor/ad/preview textures scored over alpha, UV,
  applier and HUD textures, subfolders included), an item borrows the
  sibling ad/preview texture or its product folder's thumbnail (walking
  up two folders, since the ad often sits beside the item's subfolder),
  a texture previews itself, and outfit pictures use the same scoring
  instead of the first texture found. A big catch-all folder only lends
  a picture that names the item, so another product's ad is never pasted
  over a tile; RLVa @viewtexture stops borrowing; nothing is fetched
  just for a picture and scans are bounded/cached, so scrolling stays
  fast. Honest limit: an item whose folder holds no texture or picture
  at all still shows its type icon -- there is no picture anywhere to
  borrow until one is set or captured (right-click > DREAMZ picture).

- Favorites bar square boxes (.13): Kela hated Aurora's floating-pill
  favourites row and wanted Firestorm's organised box look in the same
  top spot. The row under the islands is now square-cornered bordered
  boxes (visible border at rest, accent edge on hover), square
  thumbnails, names capped/cut so one long landmark cannot stretch the
  row, tight even gaps, and the fold/"n more" buttons, menu rows and
  grid tiles take the same square boxes so all three favourites views
  match. Click still teleports, drag still reorders, right-click menu
  unchanged. If the bar is not showing: Preferences > Interface >
  Favourites access > row under the top bar.

- Hover Sit on furniture (.13): scripted furniture (AVsitter and
  friends) reports click action Touch with no sit text, so the quick
  pill only offered a Touch box and sitting took extra clicks through
  the script menu. Sit detection now also reads the object name, touch
  text and (on scripted/touchable objects) description for furniture
  and sit words (sofa, couch, bed, chair, cuddle, "12 sits"…), matched
  as whole words so "embedded" does not count. The pill puts Sit
  first with the accent -- one click sits -- and Touch last, still
  there for the script's pose menu; on a for-sale object Buy keeps
  first place. The button now reads simply "Sit".

- Closet folder tree (.14): Kela wanted the folder view kept, with
  collapse/expand buttons, no empty-folder clutter, and clicking a
  folder showing its items as pictures. The folder tree at the left
  now has labeled Collapse / Expand buttons over it (the toolbar
  chevrons alone were easy to miss), every folder shows how much it
  directly holds, and in the Closet a "Hide empty folders" switch
  (on by default) leaves fetched folders that hold nothing out of
  the tree -- the folder being browsed and its ancestors always
  stay, and unfetched folders are never called empty. Expand now
  opens only branches already fetched instead of fetching every
  folder at once, which is what made the tree crawl and filled it
  with folders that turned out empty; the tree and the picture grid
  stay virtualized (only visible rows/tiles are laid out). Folder
  tiles in the picture grid carry their count, or "Empty", and empty
  folder tiles are dimmed, so a blank folder is known before it is
  clicked. Clicking a folder (tree or tile) still shows its contents
  as picture tiles, with breadcrumbs/history to go back.

- No toast popups, take two (.14): .13 silenced only group notices,
  group invites and messages, so alerts, offers, teleport/friend/call
  invitations and friend-online notices still popped up big on the
  side while the alert badge flashed -- Kela: "I do not want any of
  those pop-up windows." Now `dreamz_no_popups` (on by default, and
  switched on once for existing profiles by settings v59) silences
  every toast/card and the centre-screen friend/region prompts;
  everything waits listed behind the alert button's flashing numbered
  badge, answerable there. Only the necessary script windows still
  show: llDialog, llTextBox and permission questions. Turning the
  switch off in Preferences > Chat restores the popups.
- Texture picker always opens (.14): Kela clicked an upper/lower-body
  texture slot in Appearance edit and no window took her to her
  textures. The whole editor was disabled on a no-modify item, so the
  click did nothing. Texture rows now stay clickable: clicking a slot
  always opens the separate texture picker box (inventory textures
  with search and pictures, local tab with Add/Upload). On a
  no-modify item the picker title says so and applying is refused
  with a message pointing at Save As for her own copy; tint, alpha
  and parameter sliders stay modify-gated.
- Closet body-size labels (.15): every size of an outfit borrows the
  same vendor picture, so Kela could not tell which body a piece was
  for. Picture tiles now badge the body (Reborn, Legacy, Kupra,
  Maitreya/Lara X, Belleza, Slink, EvoX and more) read from folder
  and item names; a folder badges the sizes it holds, opening it
  badges each piece (a piece in a one-body subfolder inherits it).
  Body chips over the tiles filter to one size and stay picked from
  folder to folder; unfetched folders are never hidden by the
  filter, and the classic folder list is unaffected.
- iMessage receipts + typing bubble (.15): Kela asked for the
  delivered check, read, and the three-dot typing bubble. SL IM
  typing notices already existed (IM_TYPING_START/STOP); the small
  dots over the compose box are now a round iMessage typing bubble
  with bouncing dots and the name beside it. Under her last sent
  bubble in a private conversation: "✓ Delivered" once sent, and
  "✓✓ Read" only when the resident proves they saw it -- they
  started typing in the conversation or replied. Second Life sends
  no read receipt, so a resident who only reads never shows Read;
  it is never faked for other viewers.
- Teleport banner at the top (.15): Kela wanted teleports to pop up
  at the top while messages populate their own section behind the
  flashing alert button, nothing taking the whole screen. In
  no-popups mode a teleport invitation (or a request to offer one)
  now pops small at the top centre, just under the top bars, with
  Teleport / Decline on it; it folds away after 20 seconds (hovering
  holds it), its cross hides only the banner, and the offer stays
  listed behind the flashing badge until answered. Messages, group
  notices/invites and alerts stay silent in their section (To do /
  Groups & Notices) with the flashing numbered badge, as in .14.
  No banner in do not disturb, mouselook, or while the list is open;
  with popups turned back on, the ordinary toast/card shows instead.
- Easy inventory click-through (.15): Kela wants Firestorm-simple
  inventory movement with the Aurora look -- easily clicking through
  her inventory. One plain click on a folder now goes into it
  (explorer/gallery) or folds/unfolds it in place (tree and classic
  list); Ctrl/Shift clicks still multi-select, right-click still
  menus, dragging still drags. Collapse / Expand are labeled buttons
  in the main inventory toolbar (not only the Closet, not icon-only
  chevrons she could not find). Esc in the search field clears the
  search like its x. Already there and kept: arrow keys (Right opens,
  Left closes/goes to parent), type-ahead letters, Home/End/Page
  keys, Recent/Worn/Favorites tabs, drag-onto-tab/folder navigation.
- Profile texture + font Xs + filter + setup white text (.16): Kela
  could not pick her own profile texture, script profile names turned
  her letters into Xs, the colour filter laid wrong over the profile,
  and setup text was still black despite the .13 contrast fix.
  (1) "Pick my texture" button in the DREAMZ profile theme card (and
  clicking her own picture in edit mode) opens the texture picker:
  inventory search/pictures plus the Local tab's Add/Upload from her
  computer. A local file must be Uploaded first, then picked from
  inventory -- it is never saved straight as a profile texture. The
  chosen texture is her standard profile picture/banner and, with
  "My texture background" on, the themed profile background (no asset
  id in the marker). (2) The script font family now falls back through
  the whole proportional chain (chosen face, embedded Noto, decorative
  faces, system faces, icons) instead of only main+decorative, so
  cute-unicode names/statuses draw instead of X boxes. (3) Colour
  filter intensity Off/Light/Full in the theme card, Light by
  default (old markers too); texture+wash now paint behind the
  cards/text instead of over them. (4) Installer: WizardStyle=modern
  dark + WizardBackColor (Inno 6.6+; workflow now upgrades Inno so a
  preinstalled older one cannot win) because the modern light style
  kept overriding the white fonts, plus StyleControl re-applied on
  every page change for lazily created controls. Every setup page
  should now be white text on black; Kela's install screenshot is
  the verdict.
- Notification sound (.16): Kela's alerts flash behind the badge with
  no popups, and she wants to hear them arrive. "Notification sound
  (hear the flashing badge)" in Preferences > Chat, on by default at
  a soft volume, with a volume slider and Message / Group / Teleport
  test buttons. Each kind dings differently (private message, group
  notice/invite/message, teleport offer; other listed alerts use the
  message ding), every message out of sight dings (not only a new
  conversation), bursts coalesce into one ding, a login backlog stays
  silent, and do-not-disturb silences it. Turning it off restores the
  old interface-sound behaviour for messages.
- Profile cute designs visible (.17): Kela's .16 test -- animation
  worked, designs did not. Cause: .16 moved texture+wash behind the
  opaque window/cards and Light wash was ~10/255, so theme colours,
  background, script and badge were effectively invisible; only the
  on-top animation showed. Now the design paints in the visible
  overlay layer: own texture across header/foot bands, visible Light
  wash (26/255; Full 56; Off 0, frame/bands/badge/script still
  show), accent top/bottom/side bands, corner diamonds, double
  glowing frame. Script name draws in the theme colour, badge is a
  larger accent pill with reserved width (never pushed off by a long
  name). Edit card gains a live preview strip (theme script name,
  badge, status, animation) so picking a design shows immediately
  before Save. Marker parsing tolerates case/underscores
  (THEME=Pink_Glitter Badge=CROWN). Kela's test: pick a theme --
  preview strip + profile bands/frame/script/badge/background all
  show, animation still works, filter Off/Light/Full changes wash
  strength without hiding the design.
- Closet sizes under the picture (.17): Kela wants the outfit
  picture on top with the folder and its sizes under it, and the
  shapes were not showing. The capped two-body badge on the picture
  is gone; tiles are taller and every body/shape the folder holds
  shows as its own chip under the folder name (two centred rows,
  "+n" only past that). A chip click opens that size folder, or the
  outfit folder filtered to that size when pieces sit loose in it.
  Why shapes hid: an unfetched outfit folder has no child names to
  parse, and sizes buried under colour folders or only in item
  descriptions were never read. Now visible picture tiles request
  their folder and subfolders, size scanning walks three levels
  (names + item descriptions, bounded), and more bodies/shapes parse
  (Kups/Inithium, Legacy Athletic, Gen X Curvy/Classic, Hourglass,
  Petite...). A folder with no sizes known yet says "Sizes
  loading..." / "Open folder for sizes" instead of blank. Kela's
  test: Closet outfit tile = picture, folder name, Reborn/Legacy/
  Kupra chips under it; tap a chip, land in that size.
- Controls panel smaller (.17): Kela: "i also want the control to be
  smaller its big and wont get smaller." It stopped at 252 wide and
  the compact view was a fixed ~256 with no edge resize at all. Now
  the panel drags down to 168 wide (about the Classic small camera
  window), opens at 256 instead of 300, and the compact view defaults
  to that same 168 and its edges resize it too, the chosen compact
  width persisting separately from the full width (window reset
  clears both). Contents shrink with it: joysticks scale to ~49 at
  the least width (gaps tighten), the movement pad's buttons scale
  (key caps drop under 34), Walk/Run/Fly go icon-only when their
  names would not fit, Stop flying/Stand up stack, the free-camera
  banner drops its explanatory line and the key lists drop out under
  190, and the Classic movement window shares the 168 minimum. Kela's
  test: drag the Controls edge/corner in -- it keeps shrinking to a
  small panel with everything still usable; compact view is small
  and drags too; reopen and the sizes are remembered.
- Favorites bar pinned + more landmarks (.17): Kela wants the
  favorite bar stuck at the top with more LMs visible. Cause: the
  row was only as wide as the place island and access defaulted to
  the menu, so most landmarks hid behind "n more". Now the bar is
  the default (settings v60 moves existing profiles to it once,
  unfolded; a later Preferences choice stays), pinned full-width
  under the top bar, name cap tightened 132->104, and it wraps onto
  a second row by default ("Favorites bar: two rows" in
  Preferences > Layout and the bar's right-click menu; bar is only
  as tall as the rows used, 34 or 64). Drag-reorder understands
  both rows. Kela's test: bar stuck at top across the screen, many
  more LM boxes visible over two rows, "n more" only for the rest,
  toggle off = one row, fold tab still works.
- Highlight, no name (.17): Kela right-clicking to add/detach saw the
  item's entire name in a pill beside the menu and does not want it --
  she wants the item highlighted so she knows what it is. The name
  pill is gone; while the menu is open the right-clicked attachment/
  object (whole linkset) gets the strong contour outline in root/
  child colours plus a tint on every face, instead of the faint wire
  style. Detach/edit menu entries unchanged. Kela's test: right-click
  a worn item -- no name text anywhere, the item itself glows; Detach
  takes off exactly the glowing item.
- Teleport toast fix (.17): Kela: "teleports are still not showing
  up as a toast" (.16). Why: the .15 top banner was one-shot -- a
  seen-cursor advanced every frame and an offer only popped on the
  exact frame it arrived, unread, with no-popups on, no
  do-not-disturb, the list closed and the view clear. A friend's
  conversation is usually in sight when they send a teleport, and
  that marks the offer read before the banner runs, so it never
  popped; same for an offer arriving with the list open, in
  mouselook, in do-not-disturb, or with popups turned back on.
  Now the banner follows the pending offer itself: any unanswered
  lure/request pops small at the top (read or not, whatever the
  no-popups/do-not-disturb settings; side toasts/cards skip it in
  every mode so it never doubles), held back only while the list
  is open or the view must stay clear and shown as soon as that
  ends, folding after 20s actually shown or from its cross (offer
  stays in the list behind the flashing badge). Kela's test: have
  someone send a teleport while their conversation is open -- it
  pops at the top with Teleport/Decline; messages still only
  flash the badge.
- Object zoom + idle (.17): Kela: object view on the control panel
  does not zoom in much; idle movement super slow, wants a cool
  effect; AFK 3 minutes instead of 5. Zoom stops were Aurora's:
  panel zoom halted at a quarter of the usual distance, avatar
  focus at 0.5 m, object focus at 0.02 m. Now a twentieth of the
  usual distance, avatar focus 0.05 m, object 0.005 m, land
  0.02 m (wheel-into-mouselook keeps its old threshold). Idle
  camera: faster cinematic orbit (~17 s a circle, was ~52 s) with
  a gentle speed swell and pitch bob, stopping on any input as
  before. AFK idle default 3 minutes (settings v61 moves a
  profile still on the former 5 once; another length chosen in
  Preferences > Chat stays). Kela's test: Controls zoom +/slider
  in object view goes right up close; leave it 3 minutes -- away
  idle with the faster circling camera; touch anything, back.
- Selfie view close (.17): Kela (.16 screenshot): Selfie popped up
  far and top-down, whole body small -- "it should be more close
  and personal". Why: the preset offset [1.6, -0.55, 0.65] rides
  on the view base (root joint + 1 m), so the lens sat at root +
  1.65 m looking down ~34° at a focus 2 m away. Now [0.85, -0.28,
  -0.18] with focus z 0.58: lens just over eye level (root +
  0.82), arm's length in front and a touch to her right like a
  held phone, focused on the face at a gentle ~15° selfie angle,
  head and torso filling the frame. A unit test pins the geometry
  (eye level, arm's length, under 20° down, under 1.1 m from the
  face). Kela's test: Controls > Selfie (Alt+7) -- close front
  face shot at eye level, not far top-down.

### .17 Controls side rail, text hidden (Kela screenshot)
Kela sent a screenshot of the big Controls panel and asked for the
icons/views on the side, a compact side rail (Front, Side, Back...),
and the text hidden. Camera tab is now: icon-only Camera/Movement
tabs; sticks (no Orbit/Pan captions) + roll (angle only) + icon
actions (Object view, Mouselook, reset) + icon camera-presets row in
the main column, with the seven views as a 32px icon rail down the
right side (28px buttons, name + Alt+1..7 on hover, right-click
save/restore kept). The Alt-key text block is gone. Classic camera
views/presets and Movement Stop flying/Stand up are icon-only too.
Panel height drops from ~560 to roughly half. Test for Kela: open
Controls -- views down the right side as icons, hover names them,
click Back/Front etc., drag panel smaller (168 min) and bigger.
- Sit / HUD click (.17): Kela: clicking to sit says "touch" in a
  huge box, unwanted; once seated she wants to just click the item
  for the HUDs. Why: furniture hover drew the small Sit pill AND
  the big hover bubble (name/owner/Touch chip) at once, and the
  pill carried a Touch button beside Sit; seated, Sit vanished
  leaving only Touch, and a plain click on a Sit prim whose menu
  script lives in the root/a pose prim did nothing. Now furniture
  hover is the small pill alone (no bubble, no Touch button/chip):
  Sit standing, Menu seated (touches the linkset's touch-script
  prim for its HUD/pose menu). A plain click on the furniture
  while seated does the same touch directly. Kela's test: hover a
  sofa -- small Sit only, no huge Touch box; sit, click the sofa
  -- HUD/menu opens; hover seated -- small Menu pill.

### .18 DREAMZ Vivid graphics (Aelo-like + Aurora, toggle)
Kela asked for graphics like the Aelo viewer, then both: Aelo and
Aurora graphics, two presets / combined best, with a toggle. Now
Preferences > Graphics has six levels: Deluxe (RT) is the clean
Aurora look (Vulkan, GTAO, traced shadows/indirect), and the new
DREAMZ Vivid beside it is the combined best -- the former Deluxe's
full quality (192 m, LOD 3, GTAO Ultra, whole scene in probes, 16x
anisotropy, crisp 2048 textures, PBR/HDR emissive) plus bloom
(0.65) and Glow on, SSR and traced reflections, soft + contact
shadows, screen-space indirect light, sun rays, coloured sky
ambient, and a vivid grade (exposure 1.15, ACES, tone mix 0.85);
FSR anti-aliasing keeps it fast. Toggling back to Deluxe (RT)
restores the neutral grade exactly; moving the grade by hand reads
as Custom. Vivid traces, so it shares Deluxe's RT warning and is
greyed out where ray tracing is unavailable. No Aelo assets or
code -- the look is DREAMZ's own settings. Kela's test: Preferences
> Graphics, tap DREAMZ Vivid (bright, glowing, sharp, still fast),
then Deluxe (RT) (clean Aurora), back and forth.

### .18 Never logs anyone off (AFK + auto-reconnect)
Kela: "i dont want my viewer to log them off." Being away/AFK now
never quits or logs anyone off, however long: the quit-after-away
setting is gone from Preferences (a note says being away never logs
you off), a length saved by an older build is cleared once on load
(settings v62), and the 3-minute AFK idle only plays the away
animation/orbit while the session stays logged in (AgentUpdate
keep-alive 1/s and ping 5 s already ran on the net thread,
background included). After a lost link or a region restart the
viewer also reconnects by itself -- back to the same place -- when
the password is remembered: first try after 10 s, then 20/40/80/
120 s, five tries, Escape on the login screen cancels; a kick is
never logged back in. Without a remembered password it cannot
reconnect alone and the Reconnect button stays. Kela's test: go
AFK well past 3 minutes (still logged in, away animation only);
Preferences > Chat shows no quit-after-away; lose the connection
with Remember password on and watch it reconnect to the same spot.

### .18 Firestorm-simple controls/layout, no Touch/Sit on hover
Kela: hovering things still showed "touch" and "sit" and she does
not want that; she wants Firestorm controls with a little Aurora
style, and "like how simple Firestorm setup is to use, but
Aelo+Aurora graphics". Now hover never says Touch or Sit anywhere:
no pill, chip, card button or legacy word (the Touch flag and
Touch/Sit/Menu hover actions are gone from the model). Controls are
Firestorm-simple in the Aurora/DREAMZ style: plain left click does
the object's own click action (touch its script, sit, buy, pay --
cursor shows the action), right click opens the styled pie menu
(Touch / Sit here / Buy / Pay...), seated plain click on furniture
still touches it for its HUD/pose menu. The only hover pill left is
Buy (with price) / Pay on vendors, confirmation before any L$.
Simple layout, one-time at settings v63 (fresh profiles too):
pie menu, full-width classic bars (per-account interface file gets
a one-time marker so the move sticks once), classic one-window
inventory tree, labeled toolbar, favorites pinned top in two rows,
WASD letter keys move, no MMO/world-mouse-walk extras. Kept as she
likes them: iMessage bubble chat, Closet, small side-rail Controls,
profiles, and Vivid/Deluxe graphics untouched (Preferences >
Graphics toggle). Everything can be changed back in Preferences
afterwards and then stays. Kela's test: hover a sofa/vendor -- no
Touch/Sit text anywhere; left-click sofa/vendor, right-click for
the pie menu; bars/inventory look simple and familiar; Vivid vs
Deluxe still toggles in Preferences > Graphics.

### .18 Teleport toast top right
Kela: "i also want the teleports to go to the top right." The
teleport banner (.15/.17) was anchored top centre; it now anchors
to the top right corner, just under the top bars with a small
right margin, in both interface styles (one shared banner). All
.17 behaviour kept: pops for any unanswered offer read or not,
held while the list is open, folds after 20s shown or its cross,
messages/groups still only flash the badge. A unit test pins the
banner rect to the top right. Kela's test: have someone send a
teleport -- it pops in the top right corner with
Teleport/Decline, not top centre.

### .18 Favorites bar: fewer landmarks, one row
Kela: "the favorite bar is showing too many landmarks" --
reversing .17's more-landmarks move. The bar stays pinned at the
top, unfolded, but back to ONE row, and the landmark boxes are
wider again (name cap 104 -> 132 px), so fewer boxes show across
the top and the rest hide behind the "n more" overflow menu
(click it for the full list). Existing profiles switch once
(settings v64); fresh profiles default to one row. Two rows is
still there as an option -- Preferences > Layout "Favorites bar:
two rows", or right-click the bar -- and turning it back on
afterwards stays. Kela's test: the favorites bar is one row at
the top with fewer landmarks; "n more" opens the rest.

### .18 Firestorm movement/camera setup (exact, Aurora styled)
Kela: "i need the control to be like how firestorm is, i want the
same set up as firestorm, this is too complicated for me to move
and do stuff." One-time at settings v65 (fresh profiles too):
classic small Movement and Camera control windows (Firestorm's two
pads, DREAMZ styled) instead of the Aurora side-rail Controls;
movement/camera keys reset to Firestorm's exact table (WASD and
arrows turn, Shift strafes, E/Page Up jump and rise, C/Page Down
crouch and descend, Space stops, Home/F fly, Ctrl+R always run,
M mouselook, Esc resets camera, Alt+arrows orbit/zoom camera;
DREAMZ Alt+1..7 views stay; plain R/T camera roll unbound);
letter keys move, no MMO/world-mouse extras, right-drag no longer
orbits the camera (right click = pie menu, right held while left
steers walks forward; "Right-drag orbits the camera" toggle in
Preferences > Mouse and keyboard brings the Aurora orbit back);
hold Up to fly / Down to land; rear camera resetting on movement
and teleport, wheel zoom and mouselook on. Vivid/Deluxe graphics,
chat, Closet, profiles untouched; everything changeable back in
Preferences afterwards. Kela's test: W/A/S/D and arrows move and
turn like Firestorm, Shift+A/D sidesteps, E jumps, F flies,
Alt-drag on an object zooms/orbits, scroll zooms, M mouselook,
Esc back behind her, right click pie menu with no camera spin,
Move/View buttons open the familiar small Firestorm pads.

### .18 Object view never detaches (focus-only clicks)
Kela: "when i click object view it keeps detaching i want it to
detach when i click it to detach." Cause: Object view switched
itself off after the first focus click (one-shot), so the next
click to zoom closer was a normal touch, and a worn item whose
script detaches on touch came off; HUD clicks also bypassed
Object view entirely and touched the HUD. Now Object view stays
on across focus clicks/drags until she toggles it off, presses
Escape, moves, or closes Controls, and while it is on every
world click only focuses the camera -- HUD and name-plate clicks
take no touch/action either. Detaching happens only from the
explicit Detach menu entry. Kela's test: Object view on, click a
worn item again and again to zoom/orbit -- it stays on; right
click > Detach is the only way it comes off.

### .18 MySpace profile background everywhere (every tab)

Kela: the MySpace theme was "only doing an outline on the profile"
-- "pink glitter but there's no pink or glitter... I want that
background to be on every tab". Cause: the wash/own texture painted
behind the opaque window/cards at low alpha, with only accent bands
and a frame on top. Now each theme is a real page background: a
full-window gradient in the theme colour (new per-theme `deep`)
with its pattern scattered over it (glitter for Pink Glitter,
petals Blue Roses, diamonds Gold Luxe/Royal King, stars Purple
Haze, bubbles Mint Fresh, hearts Red Carpet/Crimson Night, stripes
Carbon Black/Army Olive, grid Midnight Steel/Cyber Blue), painted
before the header/tabs/cards of every tab, plus the theme tint
(Light 58/255, Full 104) and the pattern again over the opaque
cards, and her own texture covering the whole window (not just a
header band) when "My texture background" is on. Filter Off drops
only the tint. The edit-card preview shows the same background.
Test: pick Pink Glitter -- pink gradient + glitter over the whole
profile, then Picks/Classifieds/First Life/Feed/Notes: same pink
glitter background on every tab; own texture covers everywhere.

### .18 Simple icon controls: no hover popups, auto HUD (Kela voice)

Kela: "too much going on as far as the controls, I'm having to do
extra clicks, there's all these different pop ups every time I'm
hovering. I don't like the pop ups when I'm hovering. I just want
it to be to where it's like a icon and I can sit down or...
automatically pull up the HUD when I go to an item for like the
touch and stuff." One-time settings v66 turns every hover popup
off for existing profiles (tips bubble/card/readout, avatar/land
tips, Buy/Pay quick pill; quick pill also off by default for new
profiles) -- all still opt-in in Preferences > Layout. The cursor
icon alone says sit/touch/buy/pay and one left click does it:
standing, a click on an item whose touch script lives in another
prim of the linkset touches that prim, so its HUD/menu pulls up
in the same click (worn attachments excluded); a plain-click sit
queues an auto-touch of the furniture script once the seat lands
(parent chain rooted at that furniture, 600 ms settle, 15 s
give-up), so the pose/HUD menu pulls up by itself. Seated click
still touches for the HUD; right click pie menu unchanged; Buy
still confirms before any L$. Test: hover sofa/vendor -- no
popup at all, just the sit/hand/cart cursor icon; one click sits
and the menu pulls up; one click on a touch item pulls its HUD
up; seated click reopens it.

### .18 Firestorm control panel (exact pads, names showing)

Kela: "I don't like the control panel thing. It's too confusing...
I want it more like the Firestorm so if we can get like the control
panel to look exactly like Firestorm and how that works, that would
be good." The unnamed icon side rail is gone in both styles: the
camera pad is Firestorm's floater_camera layout -- labelled view
buttons across the top (Front/Side/Back/Shoulder, then Close-up/
Full body/Selfie, Alt+1..7, right-click save/restore), orbit and
pan joysticks with zoom between, roll, named Object view /
Mouselook / Return to avatar row, Camera presets + Position + Save
bottom row. The movement pad is floater_moveview: 4x2 held buttons
(turn/forward/turn/up, slide/back/slide/down, key caps in corners),
named Walk/Run/Fly across, Stop flying while flying / Stand up
while seated full width. Tabbed window tabs read Camera/Movement.
The v65 move now opens Firestorm's full camera floater, not the
small camera window (compact/small stays a Preferences choice).
DREAMZ styling kept. Test: View opens the named camera pad, Move
opens the named movement pad; hold forward/turn/up buttons; fly
then Stop flying; sit then Stand up from the pad.

### .18 Easy Photo camera (one-click 4K, DOF, windlight)

Kela: "I just want the camera to be easy to use but really high
quality, like when it comes to taking pictures." The Photo window
now opens with Easy Photo at the top (both styles, it is the shared
settings column): "Easy 4K -- take it now" sets 4K PNG to disk,
photo quality on, interface/HUDs out, depth of field off, and takes
the photo in the same click (first time only it sets up and lets
the one-time photo-quality warning show, never shooting past it).
Portrait (4:5, depth of field f/2.8 click-to-focus, look at
camera), Selfie (1:1, f/4, look at camera + turn to camera) and
Golden hour (portrait setup + sunset windlight) are one-tap chips;
under them the windlight sky time (Current/Sunrise/Midday/Sunset/
Midnight) is one tap, greyed when the environment is locked. All
the detailed sections stay below unchanged. Test: open Photo,
Easy Photo is first; tap Easy 4K and a 4K photo saves; Portrait
blurs the background; sky-time chips change the light.

### .18 Clock: SLT, Central and Eastern only

Kela: the top bar time should show SLT, then Central, then Eastern
-- only those three -- so people know what time it is in their zone.
The clock now reads e.g. "6:18 AM SLT · 8:18 AM Central · 9:18 AM
Eastern" in both bar styles (classic and islands), all derived from
the grid-corrected instant with each zone's own daylight saving
(America/Chicago, America/New_York; Central is SLT +2 h and Eastern
SLT +3 h all year). The system-island tooltip and the clock hover
list the same three. Clicking the clock still switches the zone the
chat and search times follow (SLT or local); seconds and 12/24-hour
settings apply to all three. Test: top bar shows the three times
side by side, Central two hours ahead of SLT, Eastern three; hover
lists SLT/Central/Eastern.

### .18 No crash in crowded regions (auto quality + GPU recovery)

Kela: crashed last night in a crowded Second Life region, "I don't
want any problems with crashing" -- it may have been the crowd.
Continuous autotune is now on by default (fresh profiles, and
existing profiles once at settings v67): a 30 fps floor, avatars
past 64 m drawn as impostors first, then avatars in full and draw
distance lowered a step at a time, all given back when the region
quiets so quiet places keep the full Vivid/Deluxe look; her own
values are never overwritten in the settings file. The same move
turns GPU-loss recovery back on and sizes the texture budget from
the card again, so a crowd cannot push video memory past budget.
A GPU device loss now always recovers in place (session and world
kept): the first loss as it was, the second and every later loss
within minutes at the safe Potato level with her settings kept
aside to restore -- a loss no longer closes the viewer on the
third strike; only a renderer that cannot be made again at all
does. Turning autotune/recovery off afterwards stays. Test: go
to the crowded place that crashed -- frames hold near 30, far
avatars go impostor and draw distance steps down instead of a
crash, then quality comes back in a quiet region; Performance
window shows autotune running continuous.
- Windlights + Realistic HD (.18, Kela: "I like the wind lights from Firestorm. Can we incorporate like all the different wind lights from Aurora and from Firestorm... super realistic... high definition... 8K 4K... extremely real like GTA 6"): Firestorm's whole Windlight set was already built into the executable but only used as a day-import fallback, so none of it was pickable. Now all 768 skies, 58 waters and 18 days are listed (searchable) in the Environment selector and the photo Light list, after her own inventory settings, beside Aurora's Sunrise/Midday/Midday Legacy/Sunset/Midnight and four DREAMZ skies (Realistic Midday, Golden Hour, Blue Hour, Midnight Diamond). Built-ins carry stable synthetic ids and convert from the archive locally -- picking, saving for next login, parcel saves and photo light all work without a grid fetch. New graphics level "DREAMZ Realistic HD" beside Deluxe (RT) and DREAMZ Vivid in Preferences > Graphics: 320 m draw, LOD 4, 32 avatars at no complexity limit, 8192 particles, ultra shadows/water/mirrors, GTAO Ultra, traced shadows/indirect/reflections, SSR, whole scene in probes, 16x anisotropy, 2048 textures, natural filmic grade with subtler bloom -- rendered at native resolution (render scale 100%, auto-scale off, SMAA instead of FSR upscaling) so a 4K/8K screen shows true detail. Heaviest level, her tap, same ray-tracing warning/greying as Deluxe/Vivid; aliases realistic/hd/4k/8k. Test: Environment sky/water/day lists -- search a Firestorm name (e.g. Atmos, Pink, Default), pick a sky, a water and a day, relog and it is still on; photo Light picks one too. Preferences > Graphics > DREAMZ Realistic HD vs Vivid vs Deluxe (RT) in a pretty place.
- Idle that visibly moves (.18, Kela: "the idol [idle] it doesn't move like how I wanted it to"): the static away pose was playing over the idle stand variants, so the avatar looked frozen, and the camera orbit was easy to miss. With AFK idle on, the away pose no longer plays (the AWAY flag and away autoresponse still say away), stand poses shift every 3.5-7 s -- never the plain stand, never the same pose twice (AO stands still cycle on their own when the AO is on; seated, the camera still moves) -- and the camera does a GTA-style cinematic shot: a full orbit in about eleven seconds with a speed swell, a pitch bob and a slow dolly breathing in and out, all bounded so a long AFK never drifts. Any input stops it as before. Test: leave it 3 minutes standing -- camera circles and dollies, avatar keeps shifting pose; touch a key and it is hers again.

### .18 Customizable skins: tab colours, Firestorm Style + MySpace skins

Kela: tabs should be a different colour, skins like Firestorm's,
MySpace themes with her own background, really customizable --
people modify the colour, all skins available. Preferences >
Appearance > Skin now lists every skin in one place: Signature,
For Her, For Him, Firestorm Style (Classic Dark, Vintage Grey,
Starlight, Sunset Glow, Ocean Deep, Forest Night -- familiar
classic looks as DREAMZ colour presets, no Firestorm assets) and
MySpace (Pink Glitter, Gold Luxe, Purple Haze, Mint Fresh, Red
Carpet -- same names/colours as the profile themes, so the viewer
matches the profile background). Every skin carries its own tab
colour: the active tab's underline/lit face (and count tabs) wear
it, different from the accent, previewed as a stripe on the skin
card. A new Tab color picker beside Accent/Window background/Text
modifies any skin's tabs; accent/background/text pickers modify
the rest, live, persisted, readability-guarded. A note points to
the profile for the MySpace background and own texture on every
profile tab. Test: Appearance > Skin, tap Classic Dark then Pink
Glitter -- whole viewer and tab colour change; pick a Tab color
-- only tabs change; reset all returns to Royal.

### .18 Performance for everyone (non-gaming laptops, FSR, dynamic quality)

Kela: "keep it to where it doesn't run slow... work for people who
don't have gaming laptops... but they get the good quality
connection and all that." Potato/Low/Medium now upscale with FSR
(Performance/Balanced/Quality, RCAS 80) instead of drawing every
pixel with no/FXAA anti-aliasing, so the picture stays sharp at a
fraction of the GPU cost; an integrated GPU or small dedicated
card starts a new profile on Low (Mac keeps its MidHigh Medium),
and settings v68 moves a profile still exactly on Potato/Low/
Medium to that level of now (customized profiles kept).
Continuous autotune (v67, 30 fps floor) gains dynamic resolution
as its last lever: once avatars or draw distance reach their
floor and frames are still slow, resolution steps down one FSR
mode (to Performance at most, never Ultra) or one render-scale
step (100/85/67/50), held apart from the user's values like the
other levers -- the saved file and the graphics level shown keep
the user's, stopping gives them back -- and steps back up when
the other levers are fully the user's again and there is room.
Test: on a modest laptop pick Low/Medium -- FSR on, picture
sharp, smoother than native; in a crowded region watch quality
ease down (impostors, distance, then resolution) instead of
slideshow/crash, and come back in a quiet place; Preferences >
Graphics still shows your level, not Custom, while it eases.

### .18 Vivid toned down + silent memory guard, no memory-full popup

Kela: Vivid was "super super high glow", blurry and too bright,
and a notification said her memory was too full while using the
viewer; then: remove the "video memory full, world cannot be
drawn" popup/protection, keep drawing when clicked to another
tab, ease silently, never stop. Vivid now: bloom 0.65 -> 0.25,
exposure 1.15 -> 1.05, tone mix 0.85 -> 0.75, sun rays
0.5 -> 0.25, screen indirect 2.0 -> 1.0, firmer shadow edges,
CAS sharpen 0.6 -> 0.75 and FSR sharpening 80 -> 95, so the
Aelo-like colour stays but the picture is sharp, not washed.
Settings v69 moves a profile still on the exact former Vivid
grade to the toned one once (hand-chosen values stay) and turns
the background pauses off once more. Memory guard: the texture
target now keeps 768 MB / 25% of the driver budget in reserve
(was 512 MB / 20%) and pressure eases to 80% of target, so
textures lower silently before video memory is ever full. The
"video memory is full" notice and window title are gone, and
memory no longer pauses the 3D drawing in any window state --
clicked away to another tab included; quality eases, the world
keeps drawing. Honest limit: if another program truly takes
every byte, render targets still cannot be made until room
frees; the interface stays usable and the world returns on its
own, with no popup. Test: Preferences > Graphics > DREAMZ Vivid
-- bright colour, no blur glow; crowded place + click to
browser/other tab -- world keeps moving, no memory popup/title,
textures may soften then sharpen again.

### .18 Conversations: Firestorm tabs, iMessage bubbles

Kela: "I hate how you gotta click through the side for the
conversation part... I like the Firestorm build when it comes to
conversation where you could just click stuff, it's easier. I love
how it looks like iMessage." The default DREAMZ style no longer
uses Aurora's side column/workspace: conversations are Firestorm's
easy click tabs (Nearby, Contacts, then one tab per conversation,
unread flashing, right-click menu, drag to reorder/pop out), pinned
people stand first in the tabs, and the pane keeps the iMessage
bubbles, delivered/read marks and typing bubble. Aurora/Compact
workspace styles remain a Preferences choice. Test: open
Conversations -- tabs to click, no side column to click through;
click a person, bubbles look iMessage; pin someone (right click)
and their tab stands first.

### .18 DREAMZ cute fonts + Small/Medium/Large message size

Kela: "more cuter fonts... create some fonts only that will be used
on my viewer... six different fonts, some cursive, some bold...
small, medium, large" for messages. Six DREAMZ-exclusive cute fonts
in Preferences > Appearance > Font, under the classic four: DREAMZ
Script and DREAMZ Cursive (cursive), DREAMZ Rounded, DREAMZ Bubble,
DREAMZ Bold and DREAMZ Handwritten -- OFL faces (Dancing Script,
Great Vibes, Quicksand, Baloo 2, Poppins, Caveat; licenses in
assets/fonts) bundled under DREAMZ names, applying to messages and
the whole interface, with the embedded Noto fallback behind them so
scripts they lack never show as squares. Preferences > Chat gains
one-tap Small / Medium / Large message size above the existing
chat text-size slider, which still fine-tunes. Test: Appearance >
Font, tap each cute font -- messages and menus wear it, preview
updates; Chat > Message size Small/Medium/Large -- bubbles and
nearby chat resize at once.

### .18 Money: Apple Pay / Cash App style, black tap-to-pay card

Kela: money requests, purchases and receiving money should look
like Apple Pay / Cash App -- a cute black card, tap to pay with
the cool effect, requests in messages with a Pay button. The
black DREAMZ card (crown, diamond sparkles, electric blue) is
now the default way to pay a resident, a group, an object/vendor
and a purchase (Buy original/copy/contents): hold the card on
the reader until its four lights are on, or tap Pay/Buy and it
holds for you; letting go early cancels. Settings v70 turns it
on once for existing profiles and keeps payment confirmations
on -- nothing ever pays by itself, and the confirmation above
the threshold still asks. The Pay window has a Pay | Request
toggle: Request sends an ordinary IM ("💎 Money request ·
L$500 · note", readable in every viewer) that shows in messages
as a request card -- amount big, note, Pay button opening the
Pay window prefilled for the tap-to-pay hold. Received and sent
payments show in messages Cash App style: amount big, Received
or Sent with a check, then the note. Honest limits: the Legacy
(Firestorm) pay window keeps its plain buttons, and a request
to someone on another viewer arrives as the plain text line.
Test: Pay someone -- black card, hold to pay, let go early =
nothing paid; Pay window > Request > amount -- they get the
card in messages, Pay opens prefilled; buy something -- tap
the card; receive L$ -- big amount Received card in messages.

### .18 Light / dark mode

Kela: "add light mode and dark mode... if they want it to be dark
mode or light mode in world." Preferences > Appearance > Skin now
opens with a Light / dark mode group: Light mode toggle, off by
default (DREAMZ glossy black dark mode stays). On: the whole
in-world interface goes light -- ice-white panels/bars/fields, dark
navy text, DREAMZ electric-blue accents darkened to read on light --
and applies right away, no restart. Her chosen accent and tab
colours stay on top of the light surfaces; a chosen dark
surface/text colour is held while light mode is on so the toggle
always wins, and comes back when it is turned off. High contrast
(Accessibility) still replaces both. Test: Preferences >
Appearance > Skin > Light mode on -- windows, bars, chat and menus
light with dark readable text; toggle off -- back to black/blue
dark; pick a pink accent, light mode on -- pink on light.

### .18 Discord-style profile effects (avatar frame + nameplate)

Kela: "kind of how Discord has... your profile like have those
special effects and stuff and you can make your name look pretty
cool." On top of the MySpace theme/background/animation: an
**Avatar frame** decoration worn around the round profile picture
(Diamond ring, Crown, Roses, Butterflies, Flames, Neon glow,
Hearts, Stars, or None -- animated in the theme colours, crown
sits on top, butterflies orbit, flames flicker) and a **Name
effect** nameplate on the display name (Gradient letters, Glow,
Neon plate, Rainbow, Outline, or None). Both are picked in the
own-profile edit card ("Avatar frame:" / "Name effect:" rows,
live preview strip shows a mini avatar wearing the frame) and
travel in the same About marker (frame= / namefx=), so every
DREAMZ user sees them and other viewers just see the marker line.
Themed profiles wear the diamond ring + gradient name by default,
so the effect shows at once without re-picking; frame=none /
namefx=none turns each off and stays off. Reduce animations
freezes a still lit frame. Test: own profile > Edit -- tap Crown
frame + Neon plate, preview shows them, Save; reopen profile --
crown on the picture, name on a glowing plate; tap None/None --
plain again. Open someone else's themed DREAMZ profile -- their
frame/name effect show too.

### .18 Record: clear-screen video + pictures, save MP4

Kela: "add a setting directly on Second Life where we can record
and take pictures, but whenever you record it removes your HUDs
and all of that, so you have a clear screen to record on, and save
it to your computer... record videos, it'll detach everything on
your screen and only show the stuff you're recording." New simple
Record: toolbar Record button (Customize > Creation if not on her
bar) or Ctrl+Shift+R starts/stops. While recording the screen is
clear -- world alone, no bars, windows, name tags or HUDs (hidden,
not detached: everything comes back on stop; a HUD locked by RLVa
still shows) -- with one small pill at the top (time + Stop, not in
the film). The film is always MP4 (H.264, whole view, Director's
fps/quality/sound choices) saved to Videos > DREAMZ Viewer, with a
chat notice naming the file and folder when it finishes. It reuses
the Director's live-film engine, so no Director window or camera
track is needed and closing the Director no longer stops it.
Pictures: the photo button already saves without HUDs by default
(photo HUDs switch off) and without the interface. Honest limits:
MP4 encoding needs ffmpeg (found on the computer, chosen, or the
Director Recording section's pack download) -- the viewer ships no
encoder; pressing Record without it opens the Director with a
notice instead of silently failing. Chat/windows are unavailable
while the clear screen records (stop to use them); movement and
camera keys still work. Test: Ctrl+Shift+R -- screen clears except
the pill, HUDs gone; move around; Stop -- interface and HUDs back,
notice names the MP4 in Videos > DREAMZ Viewer; play it -- world
only, no pill/HUDs.

### .18 Conversations: iPhone phone, Contacts friend list, sounds

Kela: conversations like a phone -- "it'll look like an iPhone...
show your contacts... click through it and contact people
directly"; Contacts is the friend list exactly in iPhone Messages
style; the iMessage sound for conversations, other notifications
silent, groups behind the badge, conversations and teleports pop
up visibly. The default DREAMZ style now draws the Conversations
window as an iPhone (black glass handset, Dynamic Island, status
bar with SLT time, home indicator): a Messages list first --
search, pinned people across the top, Nearby, Contacts, every open
conversation with picture, last message and unread badge, then
every friend as a contact row -- and tapping a person opens their
iMessage thread inside the phone with a back chevron to the list.
Contacts opens the friend list exactly, iPhone-style (online
first, tap to message). A private conversation pops up visibly
with the iMessage sound; teleports keep popping at the top right;
group notices/messages and all other notifications are silent
behind the flashing badge. Test: open Conversations -- an iPhone
with your people; tap a friend, bubbles + back chevron; Contacts
-- friend list, tap to message; a friend IMs you -- pop-up +
iMessage sound; a group notice -- badge only, no sound/pop-up;
teleport offer -- top right.

### .18 Read at <time> (honest receipt, no fake read)

Kela: "I like how it tells you when somebody reads the message,
but is there a way that we can have it to where it says read at
and the time that they opened up the message?" Under her last
sent bubble in a private conversation it now says
"✓✓ Read at 8:42 PM" (the conversation's own clock,
beside the bubble's time) instead of plain "Read". Honest limit:
Second Life sends no read receipt, so the time is when they
first proved they saw it -- they started typing in the
conversation or replied -- which is the closest true answer to
when they opened it. Someone who only reads and never types or
replies stays on "✓ Delivered"; it is never faked. The
first proof after a message is kept, so typing again later does
not move the time, and a newer message of hers starts again at
Delivered until the next typing/reply. Test: send a friend an
IM -- "✓ Delivered"; they start typing or reply --
"✓✓ Read at <that time>", and it stays that time;
send another -- back to Delivered until they type/reply again.

### .18 GTA-style walking (optional toggle, off by default)

Kela: "when there's movement and stuff, is there a way we can make
it kind of like GTA, like when they're walking" -- then clarified:
optional Preferences toggle, off by default, not the main movement.
New toggle Preferences > DREAMZ > Movement > "GTA-style walking"
(camera.gta_walking, default off; the bulk Aurora look never turns
it on, the Legacy look turns it off). Off, movement and camera are
exactly as before (Firestorm setup). On, ground movement only: the
avatar answers the key at once (rides on the own-motion prediction)
but eases into a walk/run over a few tenths of a second (longer
critically damped glide, own_motion::GTA_GLIDE_TIME) and settles to
a stand gently on release (gentler ease-out, never overshooting
where the simulator stops it); the third-person camera trails
behind the travel (more at a run, capped 0.65 m), looks a little
ahead of where she is heading (capped 0.55 m), and swings behind a
turn gradually (relative smoothing floor while moving). Flight and
seats keep their own motion. Honest limit: only what is drawn
changes -- the keys/flags sent to the simulator and the speed the
region moves her are unchanged, so other people see the normal
walk; the smooth acceleration and camera follow are on her screen.
Test: Preferences > DREAMZ > Movement > GTA-style walking on --
hold W: she eases up to walking speed, camera trails and looks
ahead; turn with A/D: camera swings behind gradually; release:
she settles to a stop over a few steps, camera eases back. Toggle
off -- movement/camera exactly as before. Fly and sit with it on --
unchanged.

### .18 Radar open + sim join/leave in local chat

Kela: "i want it to have a open for radar, and when people join
the sim/location it lets you know in local" -- then "who joins
OR leaves sim". Radar now has its own labeled button on the
toolbar, right beside People (the default bar; arranged bars get
it once next to People/Friends, and removing it stays removed;
it is also in Customize). Tapping Radar opens People on its
Nearby (radar) tab -- everyone in the sim with distances -- and
tapping it again closes it. When somebody joins or leaves the
sim, a line now shows in nearby (local) chat by default, e.g.
"<name> joined the sim (42.00 m)." / "<name> left the sim.",
with the name a link to their profile. Existing profiles get
this turned on once (settings v71, reported to nearby chat, not
toast pop-ups); the radar options (People > Nearby > Radar
options > Joining the sim / Leaving the sim, Report to) turn it
off or move it to notifications, and that choice stays. Honest
limit: it reports who the radar sweep sees enter/leave the
region (about once a second), so a very brief visit between
sweeps, or someone the region has not told us about yet, can be
missed or a moment late. Test: tap Radar on the toolbar --
Nearby list opens; have someone teleport in -- local chat says
they joined the sim with the distance; they teleport out --
local chat says they left the sim.

### .19 Resize stays how you put it

Kela loves .18 ("the most perfect viewer") with one problem: the
camera control, minimized or resized smaller, automatically got
back bigger; whenever she resizes a HUD/window on screen it should
stay how she put it. The exact size last dragged to is now
persisted per window (user_size, with the layout) and enforced
exactly, so content measuring wider can never grow a window back;
a compact/minimized form is never wider than the full size she
set, and its own dragged width still persists separately, so
expanding returns her full size. The camera/movement panel can
also go smaller than before (least width 132, tabs/sticks/pad
shrink with it). Reset window positions and sizes still clears
it back to defaults. Test: drag the camera control smaller --
it stays; minimize it -- no bigger; expand -- back to her size;
resize another window, close/reopen and relog -- same size and
place.

### .19 Vivid less glow again

Kela tested .18: graphics "to die for", teleport finally working,
groups alert perfect -- but DREAMZ Vivid "still really glowy, it
toned down a lot but we need that fixed". Vivid now: bloom
0.25 -> 0.08 (barely a hint), exposure 1.05 -> 1.0 (no lift),
tone mix 0.75 -> 0.72, sun rays 0.25 -> 0.1, screen indirect
1.0 -> 0.6. Colour stays from the coloured sky ambient and tone
mix; the glow wash goes. Settings v72 moves a profile still on
the exact .18 Vivid grade to this one once (hand-chosen values
stay), so no re-tap needed. Test: Preferences > Graphics >
DREAMZ Vivid in the same place as the .17 screenshot -- clear
detail, no white glow over bed/figures, colour still vivid.

### .19 Per-person ringtones

Kela: teleport finally working properly; when people message,
give people certain ringtones -- an iMessage-like cool sound per
person, something nobody else does; different notification
sounds people can choose. Seven DREAMZ ringtones: iMessage
(default), Diamond, Crown, Rose, Butterfly, Cash, Classic --
distinct existing interface sounds under DREAMZ names.
Preferences > Chat > Default ringtone picks (and previews) the
sound everyone uses; right-click a person's conversation >
Ringtone gives that one person their own sound (checkmark on
their current tone, previewed when picked, Back to default sound
removes it). A private message rings that person's tone at her
notification volume; a burst from one person coalesces to one
ding, another person still rings; groups/teleports stay silent
behind the badge, do-not-disturb stays silent, and the
notification-sound toggle still turns all of it off. Test:
Preferences > Chat tap each ringtone -- hear it, checkmark moves;
right-click a friend's conversation > Ringtone > Cash -- hear
the preview; they message you out of sight -- Cash sound; someone
else messages -- the default sound.
Realistic HD black screen (.19, same report): the .18 maximums
(320 m, LOD 4, 32 avatars, ultra mirrors/water, probe 512 m,
native resolution, traced reflections) overran video memory and
drew black. Capped to 256 m, LOD 3, 24 avatars, mirrors/water 2,
projector shadows 4, probe 256 m, exposure 1.0, bloom 0.08 --
still native resolution and past Vivid in detail, at a load a
gaming laptop draws. Settings v72 also moves a profile still on
the exact .18 Realistic load to the capped one once. Test:
Preferences > Graphics > DREAMZ Realistic HD -- world draws (no
black screen), sharp native picture; if it still blacks out,
screenshot + tell Kelz the place.

### .19 Recording pack (ffmpeg) download fixed

Kela pressed Record, Director asked for ffmpeg, and the download
failed: "the file was not the one expected, nothing was
installed". Cause: the update feed was repointed to DreamzTeam
(so DREAMZ can never update itself into Aurora), and the pack
download rode along -- it asked DreamzTeam for an `ffmpeg-1`
release that does not exist there. DREAMZ publishes no ffmpeg
pack; the exact archive pinned by size + SHA-256 lives on the
upstream release (as PRIVACY.md already disclosed). Pack
downloads (ffmpeg, and the media plugins pack with the same bug)
now fetch that pinned upstream archive through a narrow
allowance: only `ffmpeg-<n>`/`media-plugins-<n>` pack zips
upstream validate -- no upstream viewer release, page or feed
ever does, so the update feed stays DREAMZ-only. Size/SHA-256
verification before install is unchanged. Test: Ctrl+Shift+R >
Director > Recording > Download ffmpeg -- progress runs to the
full size, installs, then Record clears the screen and the MP4
lands in Videos > DREAMZ Viewer.

### .19 HUDs button at the bottom (hide/show without detaching)

Kela: a dance HUD (or any HUD) takes up the screen and clutters
it; she wants an icon at the bottom to cut HUDs showing on screen
off and back on, without removing/detaching them. The Show HUDs
toggle already existed buried in World > HUDs (Alt+Shift+H); it
now also stands on the bottom bar as a labeled HUDs button right
after Appearance, and arranged bars get it there once (removing
it later stays removed; it is also in Customize). Tap it: every
worn HUD stops showing and stops taking clicks, but stays worn
and attached -- nothing is taken off. The button lights with a
crossed-out icon while HUDs are hidden; tap again and they show
back exactly where they were. The choice is saved, so hidden
stays hidden across relog until she taps it back on. Honest
limit: a HUD locked by RLVa keeps HUDs shown (the viewer says so
instead of hiding), same as the menu toggle. Test: wear a dance
HUD, tap HUDs at the bottom -- screen clears, HUD still in Worn;
tap HUDs again -- it is back; relog with them hidden -- still
hidden, button lit.

### .19 Attachment Saver (freeing spots under the 38 limit)

Kela asked whether DREAMZ can raise Second Life's 38-attachment
limit (to 48). It cannot: the simulator enforces 38 for every
viewer. What frees spots is combining: mod/copy items worn on the
same attachment point can be linked into one object and worn as a
single attachment. Appearance > Worn now opens with a 💎
Attachment Saver section: worn count out of 38, the groups of
worn mod+copy non-HUD items sharing a point that could combine
(and how many spots each group frees), and plain steps -- rez a
copy of each in a sandbox, shift-click them, Ctrl+L to link
(unscripted piece clicked last as root), rename, take, wear,
detach the separate pieces, check before deleting anything.
Honest limits in the panel: no-mod items can never be linked by
her, scripted/rigged pieces can break in a linkset, HUDs are
never suggested, and originals stay as backups. The saver only
finds and explains; it never links or detaches anything itself.
Test: Appearance > Worn -- Saver shows count/38 and any mod/copy
same-point groups; follow the steps with copies in a sandbox --
linked piece wears as one attachment and the count drops.


### .19 Blur walking completely fixed; Refresh textures button; GTA findable

Kela: "I'm kind of getting blurry, my screen is blurry right
now, when I moved it just looks weird", then "completely fix
blur walking, easy Refresh textures button" -- and, told to
look in Preferences > Aurora for GTA: "This is not Aurora
though, this is the Dreams Viewer, where am I looking?" Cause
of the blur: .18 continuous autotune's dynamic resolution
stepped the render scale / FSR mode down on the first slow
median, every 2 s, down to a blurry 50%, and only stepped back
up once every other lever was fully restored -- so walking
through a busy place blurred the whole screen and it stayed
blurred. Completely fixed: dynamic resolution NEVER steps
down any more. The picture always draws at the resolution and
FSR mode she chose; autotune still protects frame rate and
crowded regions with avatars-in-full, draw distance and
impostors, and the texture budget still guards video memory
silently. (A stepped-down hold an earlier build left in the
session is given back as soon as there is headroom; the render
scale floor in the hold is 67%, never 50.) Easy Refresh
textures button: labeled "Refresh textures" on the bottom bar
(right after HUDs; arranged bars get it once, removal stays;
also in Customize). One tap re-downloads the textures on
screen, largest first, up to 512, plus her own bakes, and
nearby chat says "Refreshing N textures around you" so she
knows it landed. The Preferences page was already named
DREAMZ in every locale; Movement is now its own tab on that
page -- Preferences > DREAMZ > Movement > "GTA-style
walking" -- and Preferences search finds it by "GTA".
Test: walk/fly around a busy place -- screen stays sharp the
whole time, no blur when moving; tap Refresh textures on the
bottom bar -- nearby chat says how many, blurry textures
sharpen as they download again; Preferences > DREAMZ (first
page) > Movement tab > GTA-style walking toggle visible;
Preferences search "GTA" lands on it.

### .19 MySpace profile: X, scroll bar, border off the edges

Kela: on a MySpace profile "there's no scroll button or like no
X so it keeps getting stuck... it has like the X and then the
border is not attached to like the edges like that." Cause: the
themed overlay painted its bands, frame and pattern over the
whole window rect, right over the scroll bar's strip, and the
profile could fill the screen edge to edge. Now: the themed
frame is inset inside the window and stops short of the scroll
bar, the scroll bar is always visible to grab, a big X sits
inside the frame's top right (painted after the theme; unsaved
edits still ask), and the profile opens and drags at most to
the screen less a 48px margin, so the title-bar X and the bar
stay on screen with room around the border. Test: open a
MySpace-themed profile -- border inset from the edges, scroll
bar visible on the right and drags, big X top right closes it;
drag the window as big as it goes -- margin remains all round.

### .19 Message notification at the top, like the teleport

Kela: "can we have it to where the messages go to the top ...
like how it is with the teleport ... I just want something
where people can see that somebody text them." A private
message now pops small at the top right in the same banner
stack as teleport invitations: the sender's picture, name,
message count and the start of the text. Clicking the banner
opens that conversation (the conversation box pops up, ready
to type); the cross folds it behind the flashing badge, and
it folds by itself after the IM toast time she chose (held
between 8 and 20 seconds). A newer message of the same
conversation pops again with its count. Group notices and
group messages stay silent behind the flashing badge, exactly
as before; do not disturb holds the message banner (it pops
when do not disturb ends, still unread), and a message already
read never pops. Teleports keep popping read or not, with
Teleport / Decline, in the same stack (three banners at once,
"+ N more" behind). The side toasts/cards skip top banners in
both bar styles, so a text never doubles. Test: have a friend
IM you while the conversation is closed -- small banner top
right with their picture and text, iMessage sound; click it --
the conversation opens; cross it -- it folds behind the badge
and the next text pops again; group chat message -- no banner,
badge only; do not disturb on -- no message banner until it is
turned off.

### .20 People separate from Messages

Kela: "separate the people from the messages, only show current
messages in the message section." The phone Messages list used to
append every friend (and a Contacts row) under the open
conversations. Now Messages shows only current messages: nearby
chat and the open conversations, pinned first, each with its last
message and unread count; searching Messages searches only those
current conversations. Contacts and friends live in People: a
labeled People button in the Messages header opens the People
window on its friends tab, and the People toolbar button is
unchanged. With no conversation open, Messages says so plainly
and points at People / compose instead of listing everyone. The
Firestorm/Aurora conversation styles keep their Contacts tab
preference as before. Test: open Messages with a conversation
open -- only nearby and current conversations, no friend list
underneath; search a friend you are not talking to -- no row;
tap People -- People opens on Friends; close every conversation
-- Messages shows the no-current-messages note, not everyone.

### .21 Phone works like an iPhone: Contacts, Messages, Calls

Kela: "i love the phone but can we also have it to where it works
like a iphone. itll show contacts, messages, calls when it comes
to the conversation tab". The phone now has iPhone bottom tabs
inside it -- Contacts, Messages, Calls -- always in sight, lit for
the tab shown; Messages carries its unread count and Calls a badge
while a call rings or runs. Messages is unchanged: only current
messages, nearby and open conversations, no friend list underneath.
Contacts is every friend, online first then by name, searchable;
tapping a contact (or its message button) opens their thread in
the phone, and its phone button voice-calls them (dimmed while
they are offline). Calls shows a ringing invitation with Answer /
Decline right there, the call in progress with its time and Leave
call, and Recent: the voice calls made or received this session,
newest first, with direction, time and length, each with message
and call-again buttons. Recent is this session only -- Second Life
keeps no call history to read -- and a call nobody made is never
listed. Test: open Conversations -- bottom tabs Contacts /
Messages / Calls; Messages still only current chats; Contacts --
friends online first, search one, tap message (thread opens),
tap phone on an online friend (voice call starts); Calls -- while
it rings Answer/Decline show, in a call the time runs and Leave
call hangs up, after hanging up the call sits in Recent and its
phone button calls back.

### .21 Draw distance stays where Kela sets it

Kela: "when i fix the draw distance it automatically goes down
that needs to be fixed". Continuous Autotune (on by default since
.18 for crowded regions) stepped the draw distance down 10 m at a
time in a busy place once avatars in full hit their floor, so a
distance she set did not stay. Autotune no longer touches the
draw distance at all, whatever the saved tuning strategy or
minimum distance says: the down step is gone, and the hold that
writes Autotune's values writes her distance exactly, never
below it. A busy place now costs avatars in full and impostors
only; if that cannot reach the target frame rate, Autotune says
so instead of shortening her view. The Performance window's
"Avatars and scene (draw distance)" choice and "Lowest draw
distance" slider are gone, and its text says her draw distance
stays. The saved strategy/minimum fields still load, inert.
Draw distance stepping after a teleport (its own Preferences
option, off unless she turned it on) is unchanged: it climbs
back up to her distance. Test: set draw distance high (say
320 m), go somewhere busy and wait a minute -- the distance in
Preferences / quick settings still reads 320 m and the view
stays that far, while avatars in full may drop; raise it again
in the crowd -- it stays raised.

### .21 Nearby chat lines only when clicked into nearby chat

Kela: "WHEN IM NOT CLICKED ON 'NEARBY CHAT' IT STILL TAKES UP MY
SCREEN I DONT LIKE THAT". The floating nearby-chat lines over the
world now show only while she is clicked into nearby chat -- the
chat bar holds the keyboard, is taking it (Enter / a letter key /
the Chat bar button), or one of the bar's pickers is open. Not
clicked on it, they take no screen at all: clicking away into the
world hides them at once, and hovering the bar, a draft left in it,
or the Conversations window open on another tab do not bring them
back. While the nearby panel itself is shown the lines are in it,
so the overlay stays off either way, and with "Conversations
window only" the floating lines never stand over the world. The
lines are not lost -- they stay in the nearby history, and radar
join/leave notices still land there; they just no longer float
over the screen uninvited. Test: stand somewhere busy without
clicking nearby chat -- no chat lines over the world; click into
the chat bar -- recent nearby lines show above it; click back into
the world -- they are gone; open Conversations on Messages -- no
nearby lines over the screen; open the Nearby tab -- lines are in
the panel as before.

### .21 Profile background behind the profile, more detailed

Kela: "THE PROFILE IS STILL HAVING A WEIRD OUTLINE. I WANT IT TO
BE A BACKGROUND BEHIND THE PROFILE, NOT LAYING ON TOP OF IT", and
backgrounds more detailed. The themed overlay that painted last,
over the cards -- colour wash, pattern, accent bands, corner
diamonds and the glowing frame stroke (the weird outline) -- is
gone entirely. Nothing themed paints over the profile any more;
only the big close X stays on top. The whole design is painted
once, behind everything, on every tab, and is more detailed: a
three-stop gradient, soft colour glows, diagonal sheen bands, her
own texture when chosen (filter strength sets its veil), the wash
tint in the background, the theme pattern at two scales, a
vignette, and the animation drifting behind the cards. Profile
cards are translucent now, so the background shows through behind
them instead of being covered. Test: open a themed profile --
no outline/frame over it, no wash or pattern over the text; the
detailed background stands behind the header, tabs and cards on
every tab and shows through the cards; scroll bar and big X
still reachable.

### .21 Private messages pop at the top, for real

Kela: "ALSO I WANT MY MESSAGES TO ALSO POP UP AT THE TOP ITS
NOT". The .19 banner existed but never showed in her hands:
the entry it follows was dropped whenever the conversation
was in sight (the phone open on that person), the IM-toast
preference was off, or do not disturb was on in the classic
style; the conversation in sight also marked the text read
the frame it landed and the banner required unread; and the
per-frame acknowledge deleted a read conversation's entry
before the banner drew. Now a private message always gets
its entry, the banner pops read or not like a teleport, and
a young read entry is kept (marked read, badge not counting
it) until the banner has had its shown time. It folds on
its time or its cross and never re-pops; a newer text pops
again. Group chats keep every gate: silent behind the
flashing badge. Do not disturb still holds the message
banner (not consumed) and it pops when do not disturb ends.
Test: with the phone open on a friend, have them text --
small banner top right with their picture, name and text,
click opens the conversation; close the phone and text
again -- banner pops; group message -- no banner, badge
only; do not disturb on, text, then off -- banner pops then.

### .21 HUD clicks grasp (dance HUD)

Kela: "WHEN IM CLICKING MY DANCE HUD ON MY VIEWER OR CLICKING MY
HUDS ITS NOT GRASPING IM CLICKING IT". Two stacked gates swallowed
the press silently. Object view (left on from the camera controls)
made every HUD click focus-only, so the dance HUD never got its
touch; and a HUD button whose script lives in a controller prim --
neither the button clicked nor the root -- carried no touch flag
where the click looked, so the press found no target at all. Now a
HUD always takes its click: Object view stays focus-only for worn
items in the world (Detach is still the explicit menu entry), but
never blocks a HUD, and a HUD prim always takes the touch,
addressed to the prim clicked so its link number and face reach
the script. Alt still drags a HUD to move it, Ctrl and the Build
tools keep their meanings, and clicking worn clothing still fires
no touch by accident. Test: wear the dance HUD, click a dance --
it starts; turn Object view on in Controls and click the HUD
again -- it still answers; Alt-drag still moves the HUD; click a
worn item in the world with Object view on -- camera focuses, item
stays on.

### .22 Right-click pie menu much smaller, not blocking the view

Kela (screenshot of the worn-attachment pie): "when i right click
anything to edit or detach, is there a way to make it not this
big". The Firestorm-style pie -- same eight directions, same
Edit / Detach / Sit / Drop / Object profile / Show in inventory /
Appearance / More places, same right-click-goes-back -- was 360
points across and covered the thing she was editing. It is now
216 across, about 40% narrower and well over half the area gone,
with the slice icons, labels and center Close tightened to match
so long labels wrap inside their slice instead of spilling over
the neighbours. Nothing moved: every action is in the direction
it was, submenus and More work the same, and the voice panel
still sits under the disc on an avatar. Test: right-click a worn
attachment to edit or detach -- the pie is small, the world
around it stays in sight, Edit and Detach are where they were
and readable; right-click ground, an object and another avatar
-- same compact pie, labels inside their slices; open More and
Appearance -- submenus the same small size, center Back/Close
still easy to hit.

### .23 Phone Contacts buttons no longer over the contacts

Kela: "THERE IS A CALL BUTTOM AND MESSAGE BUTTON OVER THE CONTACTS
IN THE PHONE WHICH LOOKS WEIRD". The Contacts (and Calls recent)
row painted the name and status across the whole row and then drew
the round message and call buttons on top of the right end, so a
long name ran underneath the buttons. The buttons now own a
reserved zone flush to the row's right edge -- two 36-point round
buttons with an 8-point gap, brightening on hover -- and the name
and status are elided into the room before them, ending with an
ellipsis instead of disappearing under a button. The Messages
rows got the same reserved right end before the unread badge and
chevron. Nothing moved: row tap still opens the thread, message
button still messages, call button still voice-calls (dimmed and
dead while offline). Test: open Conversations, Contacts tab --
every contact's name and Online/Offline stop clear of the two
round buttons at the right, long names end with ...; tap the
message button -- thread opens; tap the call button on an online
friend -- voice call starts; Calls tab recents look the same way.

### .23 Skin/tattoos stay sharp; Refresh textures sharpens, less lag

Kela: "ITS A BAD LAG FOR SOME REASON AND MY SKIN AND TATTOOS KEEP
GETTING BLURRY AND WHEN I CLICK THE REFRESH TEXTURES ITS NOT
GRASPING TO FIX IT". Diagnosis: the blur was not a stale file.
Under video-memory pressure the texture want itself was coarsened,
own bakes included, so Refresh forgetting and re-downloading 512
textures brought the same coarse level back -- and that
re-download/decode storm fed the lag. Now our own bakes (skin and
tattoos, Firestorm's BOOST_AVATAR_BAKED_SELF lane) are never
coarsened or lowered by memory pressure while the world is drawn
(paused-behind/gaming mode still drops everything). The Refresh
textures button sharpens instead: the 128 largest in-view textures
get the pressure divisor lifted off their want for 90 seconds and
cannot be lowered meanwhile, so the finer level loads from bytes
or cache already held first and stays; only failing/gone textures
are forgotten and downloaded again. Own bakes still download again
on the tap, now at full want, and the nearby-chat count includes
them. Test: busy place, skin/tattoos blurry -- tap Refresh
textures: count in nearby chat, skin and tattoos sharpen and stay
sharp, no long lag spike; tap again, no new storm. A single wrong
or stale texture still wants right-click Refresh textures on it.

### .23 Auto accept everything (never auto-pay)

Kela: "AUTO ACCEPT EVERYTHING AND FIX IT". Inventory offers were
already accepted by default, but free group invitations were behind
an off-by-default toggle, and friendship offers, calling cards and
group-notice attachments still waited for a click. Now every safe
offer accepts itself, on by default and turned on once for existing
profiles (settings v73; turning any of them off in Preferences >
Inventory afterwards stays): items and folders from residents and
objects, attachments on group notices (saved into the folder of
their type, the notice staying in the bell shown saved), group
invitations read as free, and friendship and calling-card offers
(a plain "Friend added" / calling-card notice says who). The
never-pay line is harder than before: a group invitation whose fee
cannot be read no longer counts as free -- it asks, like one with a
fee, so a hidden fee can never be charged by joining. Teleport
offers, script and experience permissions, RLVa special offers and
anything costing L$ still ask first; blocked residents, muted
givers, do-not-disturb calling cards and the reject-friendship /
reject-group-invites status modes still refuse before auto-accept
is reached. Test: have a friend send an item, a friendship offer
and a calling card, join a free group from its invitation, and
receive a group notice with an attachment -- all land with no
click and a small notice; a group invitation with a fee still
asks and names the cost; a teleport offer and a script permission
question still pop up to answer.

### .24 Control panel like Firestorm's camera floater, much smaller

Kela sent a screenshot of Firestorm's camera control panel and said
that is exactly how she wants the DREAMZ control panel to look --
the icons and movement set up that way are easier, it can adjust
bigger and smaller, and the other way was still not getting small
enough. The camera panel is now that layout in DREAMZ blue/diamond
style: a top row of small icon buttons (front, side, rear and
shoulder views, object view, mouselook, return to avatar, help at
the right), the round orbit pad with curved roll arrows in its
bottom corners, the centre zoom slider with + and - and an amber
knob, the square pan cross, then the Position... bar with its pin
(save this camera position) and the Use preset bar with its gear
(close-up, full body and selfie views, save preset, level roll,
reset camera). Every part scales with the panel width, so dragging
any edge or corner makes the whole panel bigger or much smaller as
one piece -- down to 124 wide, about 110 tall with its title --
and the chosen size persists and stays where she puts it. Existing
profiles move to the classic two-window controls in full form once
(settings v74) so this panel is what opens; style and compact
choices in Preferences afterwards stay. Test: open Camera controls
-- it looks like the screenshot; drag a corner in -- the whole
panel shrinks much smaller and stays that size after closing and
reopening; drag it back out -- everything grows together; orbit,
pan and zoom from the pads; Position... opens the camera position
window; Use preset lists saved presets; the gear has close-up,
full body and selfie.

### .24 Phone mode or Tab mode, phone apps, message sound + pop

Kela asked for a Conversations option: Tab mode or Phone mode.
Phone mode is an actual small phone/handset on the viewer, not
full screen, resizable with the size staying where she puts it
(320x580 to start, 240x400 to 430x780; Tab mode keeps its own
window size), operating like a phone: Home, Contacts, Messages
and Calls along the bottom, message people from Contacts or
Messages, private messages pop at the top and ring. The Home
screen has iPhone-style apps: Contacts, Messages, Calls, Map
(shows where she is, then opens the viewer's Map window),
Marketplace (search in the phone, then Second Life Marketplace
opens signed-in in the viewer's Marketplace window) and Browser
(type an address, opens in the viewer's Browser window) -- the
hand-off is said plainly on each app screen and the phone stays
open behind. Choose in Preferences > Chat > Notifications:
"Conversations: Tab mode or Phone mode". Bubbles profiles move
to Phone mode once (settings v74); other styles keep tabs until
chosen. The private-message ringtone she now hears is kept
reliable and testable there too: sound and the top pop-up
together by default, with Sound only / Pop-up only choices (the
pop is removed only if Sound only is chosen), per-person
ringtones preserved (right-click a conversation > Ringtone),
groups silent behind the badge, do-not-disturb holds sound and
pop until it ends, and tapping a ringtone in Preferences plays
it at her volume. A notification volume left near-silent is
lifted once; her own level is kept. Test: switch Tab/Phone in
Preferences; drag the phone smaller/bigger, close and reopen --
size stays; Home apps open; Map/Marketplace/Browser hand off;
a private message rings and pops, a group message stays silent;
Sound only rings with no pop.

### .24 Less lag

Kela noticed .23 was a little laggy. Auto-accept is
event-driven (no polling was added). The heavy spots found:
the phone Contacts named and sorted every friend and wanted
every friend's picture every frame -- rows are now cached until
friends/search change and only on-screen rows draw/load; the
pinned list and per-person ringtones were cloned every frame --
now copied only when changed; Refresh textures held the 128
largest textures at their finest level for 90 seconds, feeding
video-memory pressure -- now the 48 largest for 45 seconds,
skin/tattoos still sharpen and stay sharp, draw distance still
stays where she sets it. Honest limit: a busy region at a high
draw distance can still dip frame rate; that trade-off is hers
to set. Test: open phone Contacts with many friends, scroll;
tap Refresh textures in a busy place -- skin/tattoos sharpen
without the long lag spike.

### .24 Profile backgrounds and masculine effects

Kela asked for more profile background options beyond black,
actual roses/butterflies and textures people can input/choose,
detailed background behind the profile on every tab, and male
profile animations/effects (butterflies/falling glitter felt
female-only) without removing the female ones. New themes:
Butterfly Garden, Rose Garden, Pearl Blush, Sky Diamond and
Lavender Dream (actual rose/butterfly patterns, lighter
designs), and for him Flame King, Lightning Storm, Smoke &
Chains, Carbon Skull, Neon Crown, Skull & Rose and Smoke Neon
(flame, lightning, smoke, chain, carbon and skull patterns).
New animations for him: Flames, Lightning, Smoke, Chains,
Crowns and Skulls; new avatar frames Chains, Lightning, Smoke
and Skull; new name effects Flame, Lightning and Chrome; new
badges lightning, chain and flame. A background texture can be
chosen with the texture picker as before, or input by pasting
its UUID in the profile theme card ("Background texture
UUID") -- it travels in the profile marker (bgtex=) and draws
behind the whole profile on every tab, under the theme veil so
text stays readable. Test: edit own profile, pick Butterfly
Garden / Flame King, try the new animations and frames, paste
a texture UUID, save, and check every tab.

### .25 Diamond Dream AFK effect

Kela asked for a cool AFK screen effect instead of the GTA-feel
idle, and approved Diamond Dream: when AFK idle starts (3
minutes by default), the screen softly darkens at the edges,
diamonds and sparkles drift down, the camera slowly orbits her
like a movie (a full turn in about a minute, replacing the fast
idle spin), and a small "DREAMZ • Away" glow sits at the
bottom. Any key, click or movement snaps it back clear at once;
clicking off to another app never starts it (no blur/pause);
being away still never logs anyone off; cute idle poses/AO
stands keep cycling underneath. Toggle: Preferences > Chat >
Away and replies > Away > "Diamond Dream AFK effect" (on by
default; off leaves plain away + idle poses). Reduce animations
freezes the diamonds still and stops the orbit. Test on the
Victus: go AFK 3 minutes and watch the vignette/diamonds/orbit/
glow fade in, touch anything and confirm instant snap-back,
click off to a browser and confirm no blur, then toggle it off
in Preferences and confirm plain away.

### .25 crowded-region crash guard (with Diamond Dream)

Kela, 2026-12-19: "my viewer keeps crashing when in places with
more people." Root cause hypothesis (no crash log from her Victus
yet): continuous Autotune already protected crowded regions, but
too slowly -- one avatar fewer per measurement (30 fresh frames
plus a change interval) took a minute or more to reach the floor
at packed-region frame rates, and the 5 s resume wait after a
teleport left every avatar drawn in full through the landing
load, exactly when a crowd hits. Now severe overload (median
frame past twice the 30 fps target) steps the avatars drawn in
full down proportionally to near the floor (ours plus the five
nearest, friends/always-full still spared) in one or two steps,
read from ten frames even inside the resume wait, so landing in
a crowd sheds to impostors in seconds. Ordinary slowness still
steps one at a time, avatars come back one at a time when there
is room, and the levers are unchanged otherwise: her draw
distance never moves, dynamic resolution never steps down (no
blur walking), texture pressure still eases silently with no
video-memory popup, her own skin/tattoos stay sharp, and being
away/background still never logs anyone off. GPU device-lost
recovery already never closes the viewer (second loss recovers
with safe graphics). Test on the Victus: teleport into a busy
place (30+ avatars), stay 5-10 minutes, walk through the crowd;
farther people may turn to impostor cards quickly and come back
as it thins -- that is the guard working. If it still crashes,
screenshot any message and note roughly how many people were
around, how long after landing, and whether the whole viewer
closed or the screen froze/blacked first.
Freeze and close are both covered: the emergency shed is the
freeze guard (frames recover before the card stops answering),
and shedding before video memory fills is the close guard --
a lost device still recovers in place without closing (on by
default, second loss within minutes recovers with safe
graphics), and the only graphics-card boxes are the stall
notice after 6 s with no frame ("the graphics card is not
responding", Keep waiting / close, goes away by itself when
frames return) and the recovered alert after a driver reset.
There is no video-memory-full popup that stops the viewer;
texture pressure eases silently as before. If it still
happens, note: how long the freeze lasted, whether it closed,
recovered by itself, or showed that box (and which button),
roughly how many people were around, and how long after
landing.

.26 locale fix: the .25 Windows build failed at Verify compiled
version because en/fr/ja catalogs had every \u000A escape inside
Fluent string literals decoded to a literal newline (171 per
file), which Fluent rejects (UnterminatedStringLiteral /
ExpectedToken('=')). Re-encoded them, restored fr \u00A0, fixed
one en "colours" -> "colors", and added the missing en-GB
spelling overrides (favorites two-rows, tab color, skins note,
light-mode hint). cargo test -p aurora-i18n passes (34 tests,
all bundled catalogs parse) and cargo check -p aurora-viewer
passes. .25 tag/build produced no release; .26 carries the
same Diamond Dream AFK + crowd crash guard as .25.

.27 Add Friend + real phone handset (Kela testing .26,
2026-12-19 evening: "it doesn't give me the option to add a
friend and all of that. It says coming soon", then "can we make
it more like a phone? like for the tab it still shows like that,
like the tab and it says conversations at the top"; overall
"everything on the viewer is pretty good"). The friendship-offer
machinery already existed end to end (confirmation dialog ->
IM_FRIENDSHIP_OFFERED with calling card); the gap was the
classic/Bubbles/Legacy/phone conversation header, whose "..."
menu greyed "Add friend (coming soon)" / "Give object (coming
soon)". That menu now has real Add friend (hidden once already
friends) and Give an inventory item, the classic header gained
the workspace head's add-friend button (hidden once friends),
and the phone Contacts tab gained an Add friend button opening
the resident picker. Adjacent greyed social rows wired to the
machinery they already had: Invite to group and Share in the
conversation right-click menu, Share in the avatar/search and
conversation-log menus (opens inventory in front, RLVa @share
still refuses), Add to contact set and Look toward avatar on
the mini-map, Follow/Stop following in Contacts. The two
coming-soon locale keys are deleted from every catalog.
Phone mode is now an actual handset, not a phone drawn inside a
window: no tab strip, no "Conversations" title bar, no detach
button; the handset fills its window edge to edge (rounded
bezel, Dynamic Island, status bar with SLT time, signal and
battery, side buttons, home indicator), Home/Contacts/
Messages/Calls inside it, dragged by its status bar/bezel,
resized by its edges within handset limits, each mode keeping
its own size across switches. Close and minimize are small
circles in the status bar (tapping the home indicator also
minimizes); minimized it is a small bar named DREAMZ. Tab mode
keeps the window of tabs exactly as before. Still greyed, by
design or awaiting their own work: multi-resident Share/Pay
(Firestorm leaves multi unimplemented too), profile picture
Upload from file (inventory Change picture already works),
classifieds publish/edit (paid), picks Edit, appearance New
clothing/tattoo/body part, Places/favorites/folder rows,
event Remind me, Flickr/Primfeed/Discord toolbar buttons,
Save as Backup. Not called fixed until Kela tests on the
Victus: add a friend from a conversation's "..." menu and its
header button, from phone Contacts, accept/decline on the
other side; Phone mode looks like a phone with no Conversations
bar, drag/resize it, minimize/close from the status bar,
switch Tab/Phone and check each size stayed.

## .28 friend online/offline + sim join/leave top banners

Kela 2026-12-19: a friend logging in/out should pop up in the
same top spot as teleports/messages; she was not being notified
when people got online/offline. Root cause: presence notices
existed but DREAMZ no-popups mode silenced them and they were
not top banners. Now friend online (green dot) / offline and
radar sim entered (with distance) / left pop in the same
RIGHT_TOP stack as teleports and private messages: picture,
name, auto-dismiss, max three shown with "+ N more" queue,
click opens their conversation, do not disturb holds them
(no sound then), groups stay silent behind the badge.
Settings v75 turns both on once: Preferences > Chat >
Notifications "Friends online / offline" and the separate
"Sim join / leave pop-up". Right-click a friend's conversation
> "Notify online / offline" mutes that friend's banner+sound.
Login/reconnect friend sync and the first 20 seconds after
arriving in a region never banner people already there; sim
bursts over two coalesce ("3 people entered the sim") and
merge into a pending combined banner. Nearby-chat radar lines
unchanged. Not called fixed until Kela tests on the Victus.

## .29 iPhone phone, DREAMZ Pay, Away themes, HUD + profile fixes, Real Life filter

Real Life filter add-on (.29, folded in at Kela's request, not a separate
.30): Preferences > Graphics > Image > DREAMZ Real Life filter — one
master toggle (off by default, image unchanged while off) plus a style
picker (Real Life / Cinematic / Vivid / Soft Glow) tuned gentle for
laptop GPUs; saturation, contrast, warmth, vignette, sharpness, glow
sliders and a depth-of-field toggle sit under it as advanced fine-tuning.
Original DREAMZ grade in the existing post shader; no other viewer's
branding or code.

Kela 2026-12-20: she loves the phone and wants it like an
actual iPhone. Phone mode Home is now an iPhone-style home
screen: status bar, wallpaper (Blue Roses, Diamonds,
Butterflies, Purple Dream presets drawn in DREAMZ style, or
her own texture by UUID; saved on this computer), two swipeable
app pages with labeled drawn icons and unread badges, page
dots, and a dock (Phone, Messages, Browser, Marketplace). The
home bar returns Home. Apps: Messages, Calls, FaceTime,
Calendar, Photos, Camera, Clock, Wallet, Maps, Health, Notes,
Mail, Marketplace, Browser, Closet, Inventory, Radar,
Contacts, Settings, Wallpaper. FaceTime is honest: Second Life
has no real video calls, so it opens the selfie camera plus
voice calling. Calendar shows the SLT month, Second Life
events search, and places visited (tap to teleport back);
Maps shows region/position, the Map window, Places/favorites,
and the same history. Clock is SLT/Central/Eastern. Health is
plain viewer numbers (FPS, ping, region speed, draw distance,
texture memory budget, region). Notes are hers on this
computer, plus inventory notecards through Inventory. Mail is
group notices plus where offline IMs land. Photos/Camera,
Closet, Inventory, Radar, Settings, Marketplace and Browser
hand off clearly to their viewer windows, phone staying open
behind. Tab mode is unchanged except pinned people below.

Pinned people, iMessage-style: big round picture bubbles in a
row at the top of Messages, always there even with no open
conversation, unread count badge on the bubble, tap opens the
conversation, long-press or right-click pins/unpins, kept in
the settings across relaunch. Works in Phone Messages and in
Tab mode.

DREAMZ Pay (not Apple Pay): black tap-to-pay card in the
Wallet app with balance, Send/Request, recent transactions
this session, and the money tracker. A $ button in a private
conversation's composer sends or requests L$ with amount and
note. A request is a clickable card in DREAMZ ("X is
requesting L$Y", Pay / Decline; Pay opens the normal pay
confirm, Decline sends a polite decline) and a readable text
request in other viewers; incoming requests pop at the top
like messages. Paying shows a Face-ID-style confirm animation
during the hold. Nothing is ever auto-paid; paying always
takes her explicit hold/confirm.

Away screen themes in Preferences > Chat > Away and replies,
with animated preview thumbnails: Diamond Dream, Blue Roses,
Butterfly Dream, Purple Velvet, and male themes Midnight King
(black/gold crown), Street Royalty, Neon City, Dragon Smoke,
Carbon Diamond. Each keeps the "DREAMZ • Away" glow in its own
colours, drifts gently, freezes under Reduce animations,
snaps back instantly on input, and persists.

HUDs button fix: her explicit toggle now always hides/shows
HUD attachments visually (worn, exactly as placed, dance HUDs
included); an RLVa lock still stops detaching but no longer
keeps HUDs on screen against her click or forces Show HUDs
back on every frame. Hiding clears the HUD draw lists the same
frame. HUD clicks get an immediate press ring where she
tapped, HUD picking already runs before scene picking, and no
settings save or relayout sits on the touch path; a dance
HUD's own script/server response can still take its time.

Profile bio fix: the About/bio no longer clips. The profile
columns leave room for the always-visible scroll bar (its
strip was covering the right edge of the cards, bio text
included), the bio wraps inside its card at any window size,
and the classic profile's editable bio field grows to the
whole text inside its own scroll area with a visible scroll
bar. Background stays behind the profile; the big X and scroll
bar stay visible. Not called fixed until Kela tests on the
Victus with a long bio.

Friend rights (.29): a friend's profile shows plain labeled
toggles -- See when I am online, See me on map, Build/Edit my
objects -- with Allowed / Not allowed state, saved to the
server at once, confirmation before granting edit rights, and
a "Rights they've given me" list under it. Contacts keeps its
check-box columns for the same rights.
