# DREAMZ Viewer — Privacy

DREAMZ Viewer is made by **DreamzTeam** (Kela), as a modified version of
Aurora Viewer (GPL-3.0; see DREAMZ.md). **It is not provided, endorsed, or
supported by Linden Lab, the makers of Second Life, or by the Aurora Viewer
team.**

**DreamzTeam runs no server.** There is no DREAMZ account and no DREAMZ
backend. The viewer talks to the grid you log in to, and to other services
only for features you use, as described below. This file describes the
behaviour verified in the DREAMZ source code; the full source is public in
this repository if you want to check it yourself.

## Logging in to Second Life

- Your username and password are sent **only to the grid you log in to**
  (Linden Lab, for Second Life), over its normal login protocol, the same
  way any viewer does. They are never sent to DreamzTeam or to the Aurora
  team.
- At login the viewer identifies itself to the grid with its own viewer
  channel, **"DREAMZ Viewer"**, and its version number, so the grid can
  tell which viewer and version connected.
- If you use "remember me" / saved accounts, those details stay on your
  own computer. Never share your password with anyone, including anyone
  claiming to be DreamzTeam support — support will never ask for it.

## Crash and bug reports (only with your action)

- Crash reports are written to a **local file on your computer** first.
  Nothing is uploaded automatically.
- The crash window and the **Report a bug** button can open a pre-filled
  GitHub issue in your browser on the DreamzTeam/DREAMZ-Viewer tracker.
  **You review the text and submit it yourself**; if you close the tab,
  nothing is sent. Direct in-viewer submission is disabled in DREAMZ.
- Report text is filtered before it is shown to you: log excerpts use a
  closed vocabulary and lines that could contain chat, passwords, tokens
  or session data are excluded. Still, read the report before submitting
  it — a GitHub issue is public.
- Submitting an issue sends that text to GitHub under your own GitHub
  account, under GitHub's privacy policy.

## Downloads the viewer may offer

- **Updates:** at launch, and then at the interval in Preferences >
  Language and updates, DREAMZ asks GitHub for the release list of this
  repository only (`DreamzTeam/DREAMZ-Viewer`, never Aurora's feed) to
  see whether a newer DREAMZ version exists. The request carries the
  viewer's user-agent (name and version) and your IP address, as any
  GitHub request does; no account, avatar, credential or personal data
  is sent. When a new version is found you are notified; nothing
  downloads until you click Update (unless you chose automatic
  downloads in Preferences), the download's SHA-256 is verified against
  the release checksum, and the installer runs only after you confirm.
  No update is ever forced or installed silently, and manual downloads
  from the releases page always remain available. Choose "Required
  updates only" / "Only at launch" in Preferences to limit checking.
- **Optional media/ffmpeg packs:** some features (for example film
  recording) can offer to download an optional pack. The viewer shows the
  size and asks first; nothing downloads until you agree, and the archive
  is verified by checksum before use. These packs are currently fetched
  from the upstream Aurora project's public releases; the request itself
  goes to GitHub like any other download.

## What stays on your computer

Settings, saved accounts, cache, logs and crash report files are stored
locally on your computer. Deleting the viewer's data folder removes them.

## Questions

Privacy questions: <https://github.com/DreamzTeam/DREAMZ-Viewer/issues>
(see [SUPPORT.md](SUPPORT.md)). Please do not post passwords or other
private details in a public issue.
