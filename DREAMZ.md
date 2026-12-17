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
  invitations can auto-accept only when free (toggle off by default; a
  membership fee always asks, L$ is never paid automatically).
  Conversations default to the DREAMZ phone style: conversation column,
  pinned people at the top (right-click a conversation to pin/unpin,
  kept in settings), iMessage-style bubbles; Aurora/Compact/Legacy
  styles remain in Preferences > Aurora > Conversations.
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

- Object view non-blocking (2026-12-16): Object view is one-shot — click to
  focus/orbit, release and it switches off; Escape or a movement key leaves
  it; Build/edit tools win over it so objects can still be selected/moved.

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

### .17 DREAMZ Vivid graphics (added before the .17 upload) (Aelo-like + Aurora, toggle)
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
