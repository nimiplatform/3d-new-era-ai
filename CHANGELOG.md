# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org).

## [Unreleased]

## [3.13.1] - 2026-12-14

### Fixed

- Room names on the plan, in its PDF, PNG and DXF exports and on the printed sheet follow
  the interface language the way the side panel does: a room the program named ("Quarto
  2", "Suíte") reads "Bedroom 2" in English, and so do the pieces and rooms named in the
  plan's legend and schedules. A name somebody typed still shows as typed. PDF and PNG are
  set in a font with no Chinese or Arabic, so in those languages an export keeps the saved
  name rather than drawing boxes.

## [3.13.0] - 2026-12-14

### Added

- Help → About 3D New Era AI shows the running build's version, with a copy button,
  copyright, the choice of MIT or Apache 2.0, and links to the website, source and issue
  tracker. Expand Licenses and credits to read the bundled license texts and Phosphor
  notice offline or visit the contributors. The dialog is translated into all nine
  interface languages.

### Fixed

- The MCP `export` tool now creates missing folders for plans, 3D models and cut lists.
- Names the program gives what it builds now follow the interface language: a cabinet's
  sides, drawers, doors and handles, a countertop's slabs, a cove's boards and LED strips,
  a sofa's cushions, a new storey, and the demo's rooms. The left panel's furniture and
  rooms, the storey menu, the furniture list and the cut list showed them in Portuguese
  in every language. A name somebody typed still shows as typed.
- The browser editor no longer stops when a folder of ours is asked for: with no settings
  folder in a browser, the last resort was the system's temporary folder, which panics
  there ("no filesystem on this platform"). It now answers a path that reads nothing, and
  CI's browser clippy refuses `std::env::temp_dir` in the editor's crates (core, MCP, app),
  as it does the system clock.
- A computer whose GPU no backend opens is one error report, not one per backend tried: the
  window giving up on Vulkan, then OpenGL, then OpenGL through X11 was a dozen reports from
  one machine. The editor reports once, when nothing is left to try.
- The site no longer reports errors that only a browser extension raised in the page (a
  crypto wallet rejecting its own promises: every frame is the extension's); an error whose
  stack also passes through the site is still sent. A page where another Sentry replay is already
  running starts without its own instead of failing to start.
- An MCP client asking about a session that had already ended is no longer reported as an
  error of the editor's MCP server.

## [3.12.1] - 2026-12-09

### Fixed

- Work an AI did in the browser editor is no longer lost on a refresh. With the editor open
  and signed in, an AI's calls reach the tab, and the tab wrote the project nowhere:
  `file save` only started a download, which a browser may block without a word, and still
  answered "saved". After hours of work a refresh on the project's link opened the account's
  copy, hours old, over the tab's own and then wrote it over that one. A tab opened on one of
  the account's projects now writes it to the account as it changes, the person's edits or
  the AI's, without waiting for a frame to be drawn: one write at a time, at most one a
  second, each taking the project as it is then, so edits made during a write go in the
  next. A write the network or the service failed is tried again by itself; one the account
  refused (signed out, no room) waits for the next change. `file save` writes it now and
  answers `state=saved` with `cloud_revision` only once the account confirms; otherwise
  `state=not_saved`, with the download as a fallback. On opening, the tab's own copy wins
  over the link's when it holds work the account has not got and the account's copy has not
  changed since the tab last saw it; when the account's copy changed elsewhere meanwhile, or
  the link wins for any other reason, the account's copy opens and the tab's is set aside
  in the browser. If the browser refuses to keep that copy aside (its storage full), the
  tab's copy opens instead and is written to the account, over the account's newer one:
  writes do not yet check the revision they started from. A refresh keeps an AI's work
  once either the account write or the browser's own copy has succeeded; the browser keeps
  projects up to 3 MiB, so a larger one is safe only once the account has it (`file save`
  says so) or in a downloaded backup. The service takes the project at `PUT /account/projects/{id}` (and
  `POST /account/projects` for a new one), counts each write in `projects.revision`, and
  the `file` tool and the server instructions no longer say a project is kept when it is not.
- Windows opens the editor on Direct3D 12 first. wgpu's own choice was Vulkan where a driver
  has it, and Intel's Vulkan driver crashed inside `vkCreateDescriptorPool` while the device
  was made, on the very first launch; Vulkan and OpenGL stay as the next steps.
- An address the site does not have is a 404 page, kept out of search, instead of the home
  page with a 200: robots that read links out of the program's strings were recorded as
  visitors of the home page.

## [3.12.0] - 2026-12-08

### Added

- The editor speaks Arabic: "العربية" in Ajuda › Idioma / Language, or an `ar_*` locale
  (`NEWERA_LANG=ar`), Modern Standard Arabic as Saudi Arabia and the Gulf read it. It carries
  Vazirmatn UI (OFL) for the letters, first among the fonts only in Arabic: egui's HarfBuzz
  shaper joins the letters and lays a run out right to left, but splits runs by font, so a
  Latin font first would make each word a run and the words read left to right. egui has no
  bidi of its own, so numbers, shortcuts and file names inside Arabic text are turned
  around before it shapes them, and long sentences are broken into lines that each start on
  an Arabic word, since egui wraps a line after shaping it. Counts take three forms (1 جدار,
  3 جدران, 11 جدار), and numbers a decimal point. The panels still lay out left to right.
- The skills reach everyone who adds 3D New Era AI as a connector, with no plugin: "Design a
  home", "Trace a floor plan" and "Kitchens and joinery" are MCP prompts of the hosted
  server and of `newera mcp`. Claude on the web and on the phone lists them in the
  connector's menu; picked, the skill goes into the conversation with the person's request
  after it. A test keeps them equal to the plugin's `SKILL.md` files.
- The connector shows the 3D New Era AI icon: `mcp.3dneweraai.com/favicon.ico` answered 404
  and the site's `/favicon.ico` an HTML page, so chat apps and browsers showed a blank globe.
  Both now serve the icon, and the service's own pages name it.
- A room's dialog paints its walls: "Paredes" gives one finish (paint and its color, tiles,
  wood, an image) to the face of every wall that looks into the room, and leaves their other
  faces and the room next door alone. Until now a wall could only be painted from its own
  dialog, side by side as "Lado esquerdo" and "Lado direito".
- Free wall ends line up by the faces. Walls are kept by their middle line: one that meets a
  wall is drawn on to that wall's outer face, one that stops free ends on its line, so two
  walls "as long" ended half a thickness apart. Drawing or dragging a free end within 10 cm
  of a face or a drawn end of another wall square to it now stops it on that line, with a
  dashed guide up to it. Where a join makes the drawn length differ from the middle line,
  the length shown while drawing gives both ("pelo eixo", "por fora"). The layout review
  reports a free end a few centimetres off such a line as `misaligned_end`, with where it
  goes, and `edit_walls` action=align {id, end, to} puts it there.

### Fixed

- Paint on a wall looks like paint. A mural or tiles laid as thin sheets on a wall (a shape
  or a box no thicker than 3 cm) were drawn as boards proud of it, layered a centimetre
  apart: the mountains read as cut-out plywood and the moon as a puck. Such a sheet is now
  drawn a millimetre thick on the wall's face, its layers in the same order, a hair apart.
- In the "Recortadas" and "Baixas" views, what covers a wall comes down with it: tiles and
  murals laid on a lowered wall are cut at its height instead of standing on as a loose
  skin, and a lowered plasterboard ceiling or a cove hung as a piece goes, as the rooms'
  own ceilings do. A mezzanine with something on it, a pendant and a shelf stay.

- Elevations with a cut (`render_3d` with `view=front|back|left|right` and `cut`) no longer
  come out grainy and blotted. The walls the plane cuts show a solid cap across their
  thickness, where their edge-on faces used to make a grainy band, and furniture cut across
  stays open instead of being painted dark from the inside, which read as a black mass over
  the room. Doors and windows the plane passes through leave their height out of the cap.
- "Open editor" under a plan in Claude, ChatGPT and other chats opens that project again in
  a browser that was not signed in to the account. The desktop chat apps sign in in their
  own window and open links in the system browser; there the service sent the project's
  download to its sign-in page, the browser refused the redirect across origins, and the
  editor opened an empty home without a word. It now sends the person to sign in and back
  to the same link, and opens the project.

## [3.11.0] - 2026-12-08

### Added

- The editor speaks Simplified Chinese: "简体中文" in Ajuda › Idioma / Language, or a `zh_*`
  locale (`NEWERA_LANG=zh`). Chinese is the second language of the people who visit the
  site, after English, and the editor had none of its characters: it now carries a cut of
  Noto Sans CJK SC (the 3,755 most common characters and every one the translation uses,
  under 1 MB, OFL), as the last of its fonts so Latin and Cyrillic text keep theirs.
  Numbers take a decimal point, and counts one form, as Chinese writes them.
- The site speaks German, Russian and Chinese, the languages of one visitor in five after
  English. German and Russian were already in the editor, and their visitors landed on an
  English page.
- The assistant's first screen offers the AI people already have: "Usar a IA que você já
  tem (Claude, ChatGPT, Codex…)" opens Connect your AI, which now starts with a one-click
  card. Claude Code, Codex and Gemini CLI found on the PATH are registered by running their
  own command; Claude Desktop gains `newera` in its settings (over stdio, no Node.js bridge),
  everything else in them kept and a `.json.bak` copy left beside them; Cursor and VS Code
  get their install links, and Claude.ai and ChatGPT the steps for the cloud connector. What
  is found on this computer comes first. The snippets to paste stay below, under "Ou
  configure à mão".

### Fixed

- The site's "Copy" button said "Copiado" once pressed, in Portuguese, to whoever read it
  in Spanish or French.

## [3.10.1] - 2026-12-08

### Fixed

- The Snap Store package opens on a computer with an NVIDIA card. snapd hands the snap the
  NVIDIA driver, with its Vulkan driver file in a folder the Vulkan loader was not told to
  look in, so the editor found no graphics adapter, every fallback failed the same way and
  the window closed before drawing. The snap now adds that folder, and its CI checks it.
- When the GPU runs out of memory, the objects it could not make are no longer reported as
  faults of their own. Each later use of one was a validation error ("Texture with
  'egui_texid_Managed(0)' label is invalid") sent as a new crash report, when it was the
  shortage the window already warns about. Any other validation error is still reported.
- In the browser editor, the "Report a problem" button no longer floats over the
  assistant's chat, where people type: the form opens from Help → Report a problem. On the
  desktop the same item opens the repository's issues. The viewer keeps its button.

### Added

- The hosted service counts, by day, which AI clients reach `/mcp` (their own name and
  version), how many list the tools and which tools they call, with no account and no
  arguments, to tell how many load every tool definition.

### Changed

- On the website, the main download button opens the Microsoft Store on Windows and the
  Snap Store on Linux instead of a list of zips, the Linux tab gives
  `sudo snap install newera`, and the Snap Store badge sits beside Microsoft's.

- The README opens on what a person gets: a banner, the Microsoft Store and Snap Store
  badges, a short example of asking the AI, the showcase and the features in plain words,
  with a section on the ways to help, code or not. The technical reference (MCP tools,
  command line, project layout, privacy and telemetry) is folded below, unchanged. The
  Portuguese README follows the same layout.

## [3.10.0] - 2026-12-07

### Changed

- A build a newer release has replaced no longer sends its errors and crashes to the
  developers. It asks GitHub for the latest release once a run, in the background, and from
  then on keeps what goes wrong to itself; notes sent on purpose still go. What breaks in an
  old build is fixed, or being fixed, in the newer one, and its reports only buried new ones.
- The crash reporter failing to open its socket where the system does not allow one (a
  sandbox, a locked-down temporary folder) is no longer reported: it is expected there.

- The editor no longer opens on a request for support. The tool bar's right end, where the
  coffee button was, is now the assistant's button, in the accent colour, and the assistant
  says, under its first prompt, that the app is free and open and that the assistant on
  credits is what pays for its development. Supporting on Buy Me a Coffee is in the Help menu.
- The repository moved to the `3dneweraai` organization: [github.com/3dneweraai/3d-new-era-ai](https://github.com/3dneweraai/3d-new-era-ai).
  The old address redirects. Install scripts, release links, the update check, the MCP and
  plugin manifests, the site and the docs point at the new one.

### Added

- `newera-cloud` as a library: a `Remote` can also answer a tool at once, with no project and no
  job (`answers` and `answer`), for a read of the account such as what is left of it.

### Fixed

- In the browser editor, a photo asked of the assistant no longer freezes the tab and the
  browser: its renders (photo, 3D view, plan) go to the render worker the MCP already uses,
  instead of being path-traced on the page's only thread.
- A GPU lost while the editor draws no longer ends in a crash. The window used to hand egui
  one more frame for the lost device, and egui panicked when it got no staging buffer for it.
  From the loss on the window draws nothing and closes, and the editor opens again with the
  project offered back, as it already did after the panic. If the first copy of the project
  failed, it is tried again before the window closes, and only one copy is ever written at a
  time.
- On a Mac whose GPU cannot build the window's pipeline, the editor says so in a dialog instead
  of aborting at launch. An old Intel Mac on macOS 15 has a Metal compiler that refuses the
  language version wgpu asks for there (`metal3.2`); the error met wgpu's default handler,
  which panics, where a panic cannot unwind. On a Mac the device is now made before the window,
  with the editor's own error handler, and egui's pipeline is tried on it first.
- The editor in the browser no longer stops when an AI calls `sessions`, or `render_photo`
  with `max_s`. Both read the system clock, which a browser does not give a program
  (`wasm32-unknown-unknown` panics with "time not implemented on this platform"). They now
  read the page's clock. A CI lint checks the browser builds of `newera-core`, `newera-mcp` and
  `newera-app` for std's clock.
- A panic in the browser editor reaches the error reports with its own message and place
  instead of only "RuntimeError: unreachable". The wasm trap that follows it is not reported a
  second time.

- The assistant's panel reads as a chat and opens with the editor, on the desktop and in the
  browser; closing it lasts until the next launch. Requests are bubbles on the right, replies
  show bold, lists and code, and the tools a request calls fold into one live row that says
  what it is doing ("Lendo o projeto", "Colocando móveis"), with the steps behind a toggle.
  The box is pinned at the bottom: Enter sends, Shift+Enter breaks the line, and a chip shows
  the mode and its rough cost. An empty conversation offers requests to start from.
- The assistant runs on the project's credits by default. Signed out, a card offers sign-in
  with 20 free cloud photos; signed in, the header shows the balance, the free photos left,
  the price of a cloud photo, "Assinar Pro" and "Comprar créditos" (Buy Me a Coffee), and the
  account's link code to paste in the payment's note when paying with another email. Out of
  credits, a card offers Pro and the credit packs.
- The person's own key (Anthropic, OpenAI, OpenRouter) and the local model (Ollama) move to
  *Preferences → Advanced: use your own key*, and stay free and complete there.

- "Escolha um modelo antes." no longer shows above a request that is running: every provider
  has a default model, and what stopped one attempt goes as soon as a request goes.

## [3.9.0] - 2026-12-07

The hosted service no longer locks an account after a render the client gave up on, and it
keeps its renders small: photos there are drafts of at most 800 × 600 in 45 s, and the desktop
app renders the rest on your own machine. Longer renders and exports run as jobs. In the 3D, a
door in a wall pulled askew by its junction opens again, and a finish's rotation turns the
grain on the sides of furniture and solids. Session replays of the browser editor now show the
program, without the MCP address. The assistant can run on the project's own credits, with a
Credits panel. `serde_json` moves to 1.0.157 for two advisories. The paid parts of the hosted
service, and its deployment, leave this repository.

### Added

- `newera agent` runs on the project's credits with `NEWERA_HOSTED_TOKEN` (an access token of
  your account) instead of `ANTHROPIC_API_KEY`.
- On the hosted service, one network opens at most 3 new accounts in any 24 hours. Another
  sign-in for an address with no account is refused until the oldest of those is 24 hours old;
  accounts that exist sign in as before. It keeps what a new account is given (free renders)
  from being farmed.
- On the hosted service, renders and exports run as jobs. A call waits up to 45 s; one that
  takes longer answers with a job id, and the new `render_status` tool gives its result once it
  ends (kept for an hour), says it is still running, or with `cancel=true` stops it. The account
  can render again once the stopped work has really ended. Each heavy tool also has a time limit,
  its wait for a slot included: a photo or a plan 60 s, a 3D view 120 s, an export 300 s.
- `newera-cloud` as a library: a service built on it can render elsewhere. `Engine::set_remote`
  takes a `Remote`, which says which tools it renders now, adds tools of its own to the list
  (a video, say), and renders a call from the project as it is. Those calls run as jobs too, with
  the remote's own time limit, and its tools always run on the service, never in an open editor
  tab.
- The assistant can run on the project's own credits. In its panel, "Usar créditos do 3D New
  Era — entrar" signs in to the 3D New Era account with OAuth 2.1 and PKCE (S256), and the
  assistant then calls the hosted service with the account's token instead of a provider key.
  - On the desktop the editor registers once as a public client, opens the system browser and
    takes the code on `127.0.0.1` at a free port. In the browser the consent page opens in a
    new tab and comes back to the editor's page, which hands the code to the tab that asked.
  - The refresh token and the client id are kept like the providers' keys: in the system
    keychain, a file only its owner reads when there is none, or the page's storage in the
    browser. The access token is renewed before it ends, and once more after a 401. "Sair da
    conta" forgets the session and revokes it on the service.
  - There is no key and no model to choose: Haiku answers, and "Pensar mais" picks Opus. The
    request is the same one the app always sends. The per-request spending cap does not apply,
    because the service reserves the credits before each call.
  - Running out of credits (402), a session that is gone (401), and the hosted assistant
    switched off or at its daily limit (503) each get a message that says what to do.
  - The telemetry counts these sessions as `hosted` with the provider `newera-hosted`. It still
    carries numbers only.
- A Credits panel, opened from the assistant, shows the balance, the statement (newest first,
  with names for AI requests, grants, purchases, expired credit and renders) and the price of
  each render. Nothing is sold: during the test, credits are granted. The assistant's header
  shows the balance while it runs on credits.

### Changed

- `NEWERA_RENDER_THREADS` can also raise a photo's threads, up to every core. A machine that
  only renders gives a photo all it has; it used to cap at half the cores. The default is still
  half, at most four.
- The assistant with your own key starts from a basic prompt (`PROMPT_VERSION`
  `2026-12-07.basic`): read the project first, do the whole request, check the layout after
  placing furniture, and sum up at the end.

- On the hosted service, the site's own origins may call the token endpoints and the routes
  added through `router_with` (the production service's assistant on credits and its credits)
  from the browser (CORS). These calls use a bearer token and never the cookie, so the answers
  do not allow credentials. This is what the editor in the browser needs to sign in and use the
  credits.

- `newera-cloud` can also be used as a library by a service that adds routes of its own.
  - `router_with` mounts extra routes beside the service's own, and `connect` opens the
    database without migrating.
  - `MIGRATOR` exposes the service's migrations, so one migrator can run them together with
    the other service's.
  - `database` now leaves alone migrations applied by such a service that it does not know.
  - The assistant on prepaid credits (`/ai/v1/*`, its ledger and the daily reconciliation) is
    the `hosted-ai` feature, on by default. The public service works as before.

- On the hosted service, `render_photo` renders small, quick drafts: quality draft, at most
  800 × 600 with the shape kept, and 45 s. The server gives renders one core shared by every
  account, and the client stops waiting after a minute. The answer says what was lowered and
  points to the desktop app, which renders good and best photos on your own machine.
- On the hosted service, a render that would wait more than 10 s for other accounts' renders
  is refused with "ask again in a minute", instead of answering after the client stopped
  waiting.

- Session replays of the browser editor and viewer show the program. The editor draws on a
  canvas, which a replay of the page alone left empty, and texts were masked. The canvas is now
  recorded a few frames a second, right after each frame is drawn, which WebGPU needs; the
  viewer's 3D view is kept as a data URL, which the replay holds; and texts are no longer
  masked. Form fields stay masked, and a frame that shows the MCP address,
  which works as a credential, is not recorded. The privacy policy says so.

### Removed

- The paid parts of the hosted service leave this repository: the assistant on prepaid credits
  (`/ai/v1/*`), its ledger and migration `0007_ai_credits`, the billing and the daily
  reconciliation. The production service, which builds on `newera-cloud` as a library,
  brings them. What v3.7.0 to v3.8.0 published stays under its license.
  - `newera-cloud` no longer has the `hosted-ai` feature. A database that already applied `0007`
    is still accepted: `database` leaves alone migrations it does not know.
  - The assistant's benchmark (`examples/agent-bench`) and its measured runs leave too.
  - The deployment of the hosted service (`deploy-vps.yml`, `deploy/`, `app.onboard`) moves
    with it. A release of this repository no longer deploys anything.

### Fixed

- A finish's rotation (`r90`) now turns the pattern or image on the sides of furniture and
  solids, not only on floors and walls. A wall-mounted wood panel with `wood 270x25 r90` showed
  horizontal grain and plank joints on its front whatever the angle; its grain now runs up the
  panel. The server instructions say which way the grain runs at `r0`.

- The 3D opens a door in a wall pulled askew by its junction. A wall whose end joins a
  partition drawn in two pieces, meeting a few centimetres off the wall's line, comes out with
  its faces leaning: 5 cm over 90 cm in a reported plan. The plan cut the whole opening, but
  the 3D only cut faces within 3° of the wall's line, so the leaning faces ran whole over the
  door leaf. Every face that runs along the wall is now cut at its openings, as in the plan,
  and the jambs, sill and lintel reach from one face to the other.

- On the hosted service, a render the client gave up on no longer locks the account. When the
  client stopped waiting (Claude's connector drops a call after 60 s), every render after it,
  cancel included, was refused with "another render is running" until the service restarted.
  Now the render stops, the account gets its turn back, and `render_photo cancel=true` stops
  the account's own render instead of being refused.

### Security

- `serde_json` moves to 1.0.157: before it, deserializing a `RawValue` from a map skipped JSON
  validation (RUSTSEC-2026-0649).

- Session replays of the browser editor mask `body[data-mcp]`, where the editor keeps the MCP
  address, which works as a credential.

## [3.8.0] - 2026-12-06

The assistant now catches chairs turned away from their table and pieces standing in an
opening with no door, and keeps long sessions cheap. On the benchmark, Haiku 5.5 at medium
effort costs US$ 0.0085 a request on average, half of what it did in 3.7.0. It passed 93% of
the tasks, against 95% before, a difference within the measurement's noise.

### Added

- The assistant clears old tool results as a session grows. Past 60,000 input tokens,
  Anthropic removes the oldest results and keeps the last four (context editing). On the
  benchmark's four longest tasks, sessions passed 18 of 20 instead of 16, for 72% less. A long
  review that went past the 100,000-token price step now stays under it. The hosted service
  accepts the setting.

- `layout` names a chair or an office chair with its back to the dining table or desk it is
  at (`faces_away`), with the angle that turns it to the table. Before, a chair turned to the
  room sat where it should, overlapped nothing and raised nothing. A chair or an armchair at
  no table with its seat to a wall is now called `backwards`, like a sofa.
- `layout` names a piece standing in an opening with no door (`blocks_passage`). Such an
  opening is a gap of 60 to 250 cm between the ends of two walls on one line, with no door or
  window drawn in it. The check covers the gap and the 60 cm each side needs to reach it.
  Before, only openings drawn as a door or a passage piece were checked.

## [3.7.1] - 2026-12-06

### Fixed

- The hosted service's image builds again. The agent benchmark joined the workspace in 3.7.0,
  and the image's build did not copy it, so cargo could not read the workspace and the 3.7.0
  deploy stopped before publishing.

## [3.7.0] - 2026-12-06

The AI assistant comes into the editor. Before it did, a benchmark of 15 design tasks measured
which model and settings get them right, and at what cost. Claude Haiku 5.5 at medium effort
passed 95% of them at about US$ 0.02 a request. Thank you again to Sentry's Seer, which
proposed the skylight and joinery fixes below (#318, #319) and a regression test for a door
that hid a switch on the next wall (#317).

### Added

- `newera agent "request"` runs the built-in AI assistant on a project from the command line,
  with the same tools as the MCP server, called in process. It needs an Anthropic API key of
  your own (`ANTHROPIC_API_KEY`). It prints its progress and, at the end, the session's token
  use and estimated cost as JSON. Steps, output tokens and spending are capped per session.
  This is a lab tool for measuring what a design session costs before the assistant gets a
  panel in the editor.
- The editor has an AI assistant panel, on the desktop and in the browser. Ask in words
  ("a furnished 4 × 5 m bedroom") and it draws in the open project with the MCP tools. It is
  free and needs no account. It answers with your own key for Anthropic, OpenAI or OpenRouter,
  or with a local model through Ollama (experimental). The key goes straight to the provider.
  On the desktop it is kept in the system keychain. In the browser it is kept in the page's
  local storage, with a warning. Each request undoes with one Ctrl+Z. The panel shows the
  estimated cost while it works, and a Stop button.
- The panel also offers "3D New Era credits" as coming soon. Its "let me know" button asks you
  to sign in and notes the account's email. Nothing is sold.
- With telemetry on, each assistant session sends counts only: provider, model, steps, tokens,
  estimated cost, how it ended and whether it was undone. The privacy policy describes the
  assistant.
- The hosted service can run the assistant on prepaid credits, switched off by default
  (`AI_HOSTED_ENABLED`). `/ai/v1/messages` takes the Messages API format. Before each call it
  reserves the worst-case cost from the account's balance and checks the daily and monthly caps
  for all accounts. After the call it debits the real cost from an insert-only ledger kept in
  micro-dollars. The debit is capped at the reservation, so a call that costs more than its
  worst case is charged only the reservation and the difference shows in the reconciliation.
  Models without a price in the dated price table are refused, and so are images and
  documents the provider would fetch by URL or file id. With hosted credits on and
  `ANTHROPIC_ADMIN_KEY` set, a daily job compares Anthropic's cost analytics with the ledger
  for each of the last three days (UTC). It raises an alarm when the provider's cost is more
  than 5% above the debits, or when the month's margin falls below `AI_MIN_MARGIN`. Credit
  packages go into the ledger through an interface; no payment provider is connected yet.

### Fixed

- A cabinet run that ends at a wall corner leaves room for the door beside it to open. The
  corner filler was 3 cm. A door hinged on the corner side stands past its hinge, when open,
  by its own thickness plus its handle, so an 18 mm door with a bar handle hit the other
  wall. The filler is now the door's thickness plus the handle's depth plus 1 cm, rounded up
  to the next half centimetre and never under 3 cm. That is 5.5 cm with the default door and
  handle.
- `create` names any room under 1 m² in its reply (`small=r5`). A room typed in metres
  instead of centimetres is a few square centimetres. It used to pass without a word, and
  the plan came out empty.
- `create` with `px=true` now converts skylight centers along with the roof's points. Before,
  the centers stayed in pixels. A skylight centered off the roof is now refused with its index.
  Before, it was dropped without a word.
- `joinery` on a wall now takes `facing` to say which side its front looks to, and `at` on one
  side of the wall picks that side. Before, a build could only land on the face that borders a
  room, unless an exact angle was given.

## [3.6.0] - 2026-12-04

Thank you to Sentry's Seer, which proposed six of the fixes below from the crash reports
(#288 to #293).

### Added

- Crash reports now cover native crashes. A graphics driver, a stack overflow or an abort
  ends the process before a panic handler runs. A small crash reporter process now writes a
  minidump when the app dies and sends it. Panics and native crashes carry the debug-file ids
  that Sentry matches against the uploaded symbols, so each frame shows a function name and a
  line.
- Each release gets a crash-free rate. Every run of the app is a session that ends healthy or,
  on a panic, crashed. A native crash is reported as its own fatal event with the minidump; its
  session gets no end status. Each release is created in Sentry with its commits and deploy, so a new issue can
  name the change that likely caused it.
- Sentry now receives the app's log lines and the timing of every MCP tool call. Only the tool's
  name is sent, never its arguments. This shows which tools are slow or refuse most often.
- The site, the browser editor and the viewer report their errors and page load times to
  Sentry. A tenth of visits, and every visit with an error, also send a session replay. In the
  editor, all text and fields are masked. Reports go through the site's own endpoint, so no
  visitor IP address reaches Sentry, and the SDK is served from the site itself.
- The browser editor and the viewer have a "Report a problem" button. The report goes to
  Sentry's user feedback with the replay of what led to it. An email and a screenshot are
  sent only if the person adds them.
- The weekly run that warms the release build cache reports to a Sentry cron monitor. If it
  fails or does not run, Sentry opens an issue.

### Fixed

- Errors logged by other libraries no longer reach Sentry as crash reports: the X11 and
  Wayland clipboard losing its connection, the desktop settings portal answering late, and
  winit's event loop shutting down. They stay as breadcrumbs. Errors from the app itself and
  from the window, GPU and MCP layers are still reported (#285).
- `place` with both `wall` and `at` puts the piece on the side of the wall where `at` is,
  instead of always facing the centre of the house. The dry run says so (`side of at`) (#288).
- `update` keeps a wall end where it is given. It used to pull the end up to 5 cm onto another
  wall, so a T written 4 cm from a corner became a corner and the wall tapered. Now only an
  end that misses a face or a corner by 2 cm or less is welded. An end welded back to where it
  already was is no longer answered "already had the values asked for". The reply and the dry
  run name the weld in `welded` (#237).
- `joinery` with `wall` puts the build on the face of the wall that borders a room, as
  `cabinet_run` does. Before, it faced the middle of the drawing, so a carport or a yard
  wall could put a cabinet outside the house. Only when rooms border both faces, or
  neither, does the middle still decide. The reply names the face and what chose it.
  `place` with `wall` and no `at` or `facing`, and `cabinet_run` with no `room`, pick the
  face the same way. `place` and `joinery` on `wall` also put the back on the face that
  `layout` checks: where two walls drawn a few cm out of line are joined, the wall stands
  out past its drawn face, and a fridge stood 3 cm inside it. The piece now steps out by
  that much, and the reply says so (#242).
- `delete`, `move`, `accept`, `edit_history` and `edit_levels` take `v`, so a write lands on
  the plan version it names even when someone switches tabs meanwhile (#221, #289).
- A dry-run `update` with `v` answers for that version without switching the active tab, and
  its reply names the version it measured (#293).
- A hand-drawn solid is never taken for a plumbing fixture by its name. "VASO DE LA PISCINA"
  no longer asks for a toilet's water and sewer (#290).
- `update` accepts `anchor: "center"`, the default, instead of failing the batch (#291).
- The plan symbol of `sofa-l` is its L shape, so a table or rug in the corner beside the
  chaise stays visible (#292).
- An MTL texture path is read the same way when the model is drawn and when the project is
  saved (#226). Options before the file name (`-s 1 1 1`, `-bm 0.5`, `-clamp on`, `-type
  sphere`) are skipped, and the rest of the line is the name, spaces included. `map_Kd single
  house3/panel.jpg` no longer saves with "not found, left out of the file" warnings, and
  `map_Kd -s 1 1 1 wood.png` now draws its texture.
- A file the system is still asking permission for no longer stops every tool (#227).
  `edit_background` (set and trace) and the image check of `edit_model` `mat` read their
  files before locking the project. A read still waiting after 10 s answers that nothing was
  changed, and why: an iCloud Drive file prompts on macOS, and so do Desktop, Documents and
  Downloads. The other tools and the window keep working meanwhile.
- `layout` measures pieces by their real shape instead of their box. A wardrobe under a roof
  slope is `blocked` only where the slope's underside comes below its top, and `cm` says by how
  much. A door beside the high end of a straight flight passes under it. A solid drawn with
  `pts` blocks a door or a window only by its outline. An L sofa covers its seat and chaise, so
  a coffee table in the corner is not an overlap, and `measure` finds the sofa only there (#230).
- `update color` or `mat` on a group reaches the parts that draw it: a roof's panels, and the
  pieces of a group made with `arrange`. Skylights stay glass. On a joinery build or a
  `cabinet_run` countertop, whose parts are rebuilt from parameters, it is refused and names
  the field to use (`joinery p.color` / `p.front`, `cabinet_run p.top_material`) instead of
  answering "changed" while nothing on screen changed. A rebuild by `joinery` keeps a name the
  build was given, and answers with it; `p.name` renames it (#236).
- An AI client's MCP session survives the editor closing and opening again (#229). Each
  handshake is kept in the cache folder (the client's `initialize`, nothing of the project).
  A call carrying a session id the new server never saw replays that handshake and is
  answered, instead of `Session not found (HTTP 404)`, and calls arriving together wait for
  the same replay. A session the client ends is removed, and ones older than 30 days are
  cleared. A session worker that quits because its client hung up is a breadcrumb, not a
  crash report.
- `fit_roof` no longer fails with "wall must be at least 1 cm long" when a wall ends at or
  crosses a roof edge, or runs under a seam between two roof panels. Pieces shorter than 2 cm
  are folded into their neighbour, and a seam leaves no notch in the wall. A wall that still
  cannot be fitted is left as it was and named on a `failed:` line of the reply; the others
  are fitted (#231).
- `delete` checks every id before it removes anything (#222). Ids that name nothing are all
  listed at once (`missing [f248, f250]`), with the revision and the version the call looked
  at, and nothing is deleted. A part of a group, which reads list but only its group can lose,
  is named with its group instead of answering "not found". A part listed beside its own
  group, or an id given twice, no longer fails the call.
- `move` with `dry` reads the version `v` names without switching the active tab, and never
  touches the plan or its revision. The real `move` reads `to` and writes under one lock, so
  an edit made in the window in between cannot change where the piece lands (#222).
- The door-leaf check of `electrical check` and `place` flags only points behind the leaf (#243):
  on the face of the wall the door swings toward, on the door's own wall (or one continuing it
  in line), and within the leaf's width from the hinge jamb. A switch on the other face, outside
  an entrance door that opens inward, or on a wall meeting the door's wall at the corner is no
  longer reported.
- `cabinet_run` with `dry` lists the neighbouring runs it would plan again under `adjusted`,
  as the real run does. A run with `room` ends where the room does along the wall, even
  where no wall separates it from a hallway, and so do the corner runs it plans again. The
  new countertop keeps the material of the one it replaces unless `top_material` is given.
  Planned again, a row takes away all its old modules in `from`/`to`, also those a moved
  fridge or cooktop now stands on, and names the hand-drawn cabinets it leaves (#241).
- Doors and windows stay where they are when their wall is shortened or lengthened along its
  own line; only one that would fall outside the wall moves. `update` with `at` on a door or
  window puts it into the wall at that point, turned along it, and the reply says which wall
  (`openings=`) or that it stands in none. `place` keeps an explicit `hinge_right` when `into`
  turns the door, and with an explicit `angle` it keeps the angle and says when `into` is on
  the other side. A door's measured opening also gives its jambs in plan coordinates, since
  `span` counts from the wall's axis end, half a wall beyond the room's face (#238).
- The desktop editor opens on more machines (#219). The device no longer asks the GPU for
  more than it offers (older GPUs refused 8192-pixel textures and 16 values between shader
  stages). A window that cannot open now tries the next graphics backend in the same click:
  Direct3D 12, Vulkan and OpenGL on Windows, and OpenGL, then OpenGL through X11, on Linux.
  When none works, a system dialog names the GPU problem and points to the browser editor.
- A lost GPU no longer takes the work with it (#218). wgpu's out-of-memory and validation
  errors no longer close the window; they are logged, the first of each kind reported, and an
  out-of-memory error is shown in the status bar. When the device is lost (a driver reset,
  `0x887A0005`, the staging-buffer panic after it), the unsaved project is copied where the
  autosaves go, the editor opens again by itself and offers that copy back.
- Direct3D 12 starts on Windows machines with an old `dxcompiler.dll` on the path (#223): it
  compiles shaders with FXC, which every Windows has. `WGPU_DX12_COMPILER` still chooses.
- A sink or cooktop cabinet exactly as wide as its gap no longer aborts the editor (#225): the
  gap's ends crossed by a rounding hair (11.8 and 11.799999999999997) and `f64::clamp`
  panicked. Bounds worked out from lengths now go through `clamp_within`, which never panics.
- The ergonomics review counts what is there. A wardrobe in any room with a bed counts, so a
  studio with a double bed in the living room sleeps two and keeps its clothes, and is told
  it has no separate bedroom (a tip) instead of no bedroom at all. Beds, seats and wardrobes
  inside a group count, mirrored and joinery ones too. A hob whose model, description or file
  says induction is not gas. A project whose rooms name a shop, showroom or commercial suite
  and none a bedroom gets no home rules (bathroom, beds, seats, wardrobe), and a stove on
  display there gets no gas rules: `ergonomics` lists them under `not_applicable` (#235).
- The ergonomics review reads a few more things as they are: a room named "Shop" (or "Coffee
  shop") is a business, while "Workshop" and "Shopper office" are not; rooms traced on a
  reference storey no longer make the design a business; a model file that glues gas into its
  name (`cooktopGas.glb`) is a gas stove even when its description says electric ignition; and
  a plain group named after what it holds ("Camas" with two double beds) is opened and sleeps
  four.
- Clearance checks stop at walls: a TV hung on the other face of a wall no longer takes room
  in front of a wardrobe in the next room. A glass panel is in the way however clear it is
  drawn, for `measure` and for the room in front of and beside a piece; the shower or bath it
  closes is still entered past it. A `shower-glass` screen is not a shower: it asks for no
  water point and no room to walk into the box (#234).

## [3.5.0] - 2026-12-02

Thank you to everyone who built this release with us: Eugene Vereshchagin
([@eugene-vereshchagin](https://github.com/eugene-vereshchagin)) for the quantity take-offs,
stairs, roofs, DXF export, printing, autosave and the Russian editor; Kadon Dev
([@kadon-dev](https://github.com/kadon-dev)) for the docked camera control panel; and Emile
Silvis ([@emilesilvis](https://github.com/emilesilvis)) for the version tabs fix. The README
now thanks everyone who has helped the project.

### Fixed

- Long version tabs no longer overlap Compare, discipline, layer or storey controls. The
  controls take the space they need and the tabs scroll in the remaining width. When the
  catalog leaves a narrow tab row, the plan controls move into their compact menu.

### Added

- Wallpaper quantities: the new `quantities` tool and the "Papel de parede" tab of
  "Quantitativos…" in the editor (Planta menu) count the rolls the rooms take and say how to
  cut them. Each wall face the room sees is measured corner to corner, whether the room was
  drawn on the walls' centerlines or on their faces, with its ceiling height (sloping ceilings
  too); strips one roll wide are cut to that height plus a trim allowance, and a strip lying
  wholly over a window or a door becomes the short pieces above and below it. Built-in joinery and fitted
  cabinets hide the wall behind them, and the splashback between base and wall cabinets is
  left bare, unless asked. A pattern is matched straight or half-drop: every piece starts on
  the roll where the pattern is at its phase on the wall, and the pieces are cut longest
  first, each from the stretch of paper that loses least, so the short ones come from the
  offcuts. The reply gives the rolls, the least they could be with no waste, m² of wall and of
  paper, and with `cuts` every piece's roll and place; the editor saves the cutting plan as
  CSV. Bathrooms, laundries, balconies and outdoor rooms are left out unless named. The
  usual roll is 0.52 × 10 m in Brazil and 0.53 × 10.05 m elsewhere.
- "Lista de móveis…" (Ver menu): every piece of the storey on show, or of every storey with
  their storey in a column, in a table that sorts by name, catalog id, width, depth, height,
  elevation, angle, color, room, brand or price. A click picks the piece on the plan and a
  piece picked on the plan lights its row up; a double click opens its dialog. "Exportar
  CSV…" writes the table as the cut list writes its own (`;`, decimal comma, with a UTF-8
  byte order mark and names a spreadsheet would run as formulas kept as text), from the
  same rows `newera_core::inventory` gives the printed list. Picking a piece on another
  storey brings that storey up, as its tab does.
- Autosave and crash recovery on the desktop: unsaved work is copied to the app's own folder
  every 5 minutes (Preferências › Salvamento automático: 1 to 30 minutes, or off), each
  window to a file of its own that it holds locked while it runs; the copy goes once the
  project is saved or the window closed. A copy whose window is gone is offered back at the
  next launch — never one of a window still running, and not while a project opens —
  and "Recuperar" brings it back unsaved, with its file and assets where they were; that
  copy stays until the work it held is saved. The browser editor keeps mirroring every change, as it did.
- Editar › Agrupar (Ctrl+G) and Desagrupar (Ctrl+Shift+G) group the pieces picked on the plan
  and put a group's parts back, each one undo step — what MCP `arrange` already did.
- Editar › Alinhar e distribuir: line two or more picked pieces up on their left, right, top
  or bottom edges or their centers, and even out the gaps between three or more, horizontally
  or vertically, the outer ones staying put. One undo step each. Grouping, aligning and
  distributing (MCP `arrange` too) refuse pieces on different storeys.
- "Materiais do modelo" in the furniture dialog of an imported model: its named materials,
  each with the file's color or one set over it, an image over it (desktop) and how often
  that image repeats, and "Restaurar" back to the file — what MCP `edit_model action=material`
  sets, by the same names.
- Arquivo › Imprimir… (Ctrl+P): paper (A4, A3, Letter), orientation, the plan fitted or at
  1:50 or 1:100, and what goes in — the storey's plan, its furniture list as a table over as
  many pages as it takes, and on the desktop the 3D view as on screen (the browser editor
  prints the plan and the list). The PDF goes to the system's printing (`lp`/`lpr` through
  CUPS on Linux and macOS, the shell's print verb on Windows) or, without one, opens in the
  PDF viewer; "Salvar PDF…" keeps it. In the browser it opens in a new tab for the browser's
  print, or is downloaded when the browser keeps the tab from opening. A Sweet Home 3D file's page setup comes up as it was saved.
- PDFs (printing and Arquivo › Exportar planta) set their text in Ubuntu Light, the window's
  own font, embedded as a Unicode font: Cyrillic names and headings and the ⅛ to ⅞ of
  imperial lengths print as written instead of as "?", and the text can be searched and
  copied. Bold text is the same font stroked.
- The room dialog slopes the ceiling ("Teto inclinado": it follows the walls' profile, gables
  and lean-tos, instead of staying flat), and a lamp's dialog sets the color of its light
  beside its power; picking a color replaces the lamp's color temperature.
- Stairs from parameters: straight, L (on a quarter landing or three winders), U (on a half
  landing) and spiral, in the catalog (Estrutura) as "Escada reta", "Escada em L",
  "Escada em U" and "Escada caracol". Their dialog sets the shape, risers (automatic: none
  over 18 cm), going, flight width, turn, landing, column and handrail, refits the box and
  says what the steps measure — riser, going (winders measured on the walking line) and
  2R+G against Blondel's 63–64 cm. The plan draws every nosing, dashes the steps above the
  cut with a break line, and runs a walking line from a circle to an arrow; the hole in the
  floor above follows the L or the circle, not the box. MCP `place`/`update` take `stair: "l left winders n=16 going=28"`, with the
  height of the storey (plus its slab) as the rise, and reads give the riser and going back.
- Roofs generated from the plan: Planta › "Gerar telhado…" puts a hip, gable or shed roof
  over the storey's walls (or the selected rooms) with its pitch, overhang, thickness and
  eave height, and the walls follow it — one undo step. Outlines with right angles get
  hips, ridges and valleys as framed (an L meets in a valley at its inner corner); convex
  ones get hips too. A gable wing turns its ridge so its gable ends are outer walls, and
  hips an end that would stop inside the building, so no wing leaves a step; a square
  slopes on two sides, not four. An overhang that would close a notch is refused.
  Skylights cut glass into every panel of the face they reach. MCP `create` roofs take `from: "walls"` or room ids
  (walls and rooms drawn earlier in the same call count), any outline in `pts`, and
  `kind: "hip"`.
- The plan as DXF for CAD: Arquivo › Exportar planta › "DXF para CAD (camadas, cm)…" and MCP
  `export` to `.dxf` write the current storey on named layers — WALLS (and WALLS-HATCH),
  DOORS, WINDOWS, ROOMS with their names, DIMS, TEXT, FURNITURE, ELECTRICAL and PLUMBING.
  The file is DXF R12, which has no units: one drawing unit is one centimetre, and the
  header also sets `$INSUNITS` to cm for the readers that honour it.
- The editor speaks Russian: pick "Русский" in Ajuda › Idioma / Language, or let it follow a
  `ru_*` system locale (`NEWERA_LANG=ru`). Every label and the catalog are translated, and counts
  agree with their number as in Ukrainian: "1 стена", "3 стены", "5 стен".
- "Preferências…" (Editar menu, Ctrl+,): one window with everything the editor keeps between
  runs — language, theme, unit, how furniture is drawn on the plan, error reports — and the
  folders it reads the model library and plugins from. The Ver and Ajuda menus keep setting
  them one at a time. These are the window's own: MCP answers in cm whatever the unit shown.
- GitHub Sponsors: a Sponsor button on the repository (`.github/FUNDING.yml`), sponsor badges
  and a Sponsors section in both READMEs, and GitHub Sponsors next to Buy Me a Coffee on the
  support page.
- Stretch ceilings: `quantities` with `what=stretch_ceiling` and the "Teto tensionado" tab of
  "Quantitativos…" count, for each room inside its walls, the film panels (laid along the
  room's own walls the way that takes the fewest panels, then the least film, then the
  shortest seams: seamless when the room is no wider than the film, 3.2 m by default), the
  welded seams, the perimeter profile cut from bars with the short ends from the offcuts, the
  masking insert, the fasteners, the inside and outside corners, a mounting platform for
  every light on the ceiling (a ring for a spot, a frame for a panel, a hook plate for a
  pendant or a ceiling light) and a bypass for every pipe through it. The film hangs 5 cm
  below the slab, more where recessed spots (7 cm) or panels (6 cm) need it, and the reply
  says the finished height; on a sloping slab the panels, the seams, the area and the profile
  are measured on the slope, each band of film as wide as the steepest plane under it allows, and a light counts as on the ceiling by the slab right above it. A stair's
  void to the storey above takes no film and gets profile round it; a pipe gets a bypass only
  if it goes through the film. Parts of a room a band of film crosses apart, like the arms of
  a U, are panels of their own; a last band too narrow to weld shares the width with the one
  before it when both halves still fit the film, and film goes only where the slab is known. The editor saves the shopping list as CSV.
- Tiles: `quantities` with `what=tiles` and the "Pisos e azulejos" tab of "Quantitativos…"
  count the floor and wall tiles of the rooms. Each surface is laid as a grid with its joints,
  straight, in a running bond or on the diagonal, squared to the room's longest wall and
  started from the centre or a corner, whichever takes fewer tiles; every cell the surface
  fills is a whole tile and every other one a piece, cut from what earlier cuts left when it
  fits (two diagonal edge triangles from one tile, when each lies within half of it clear of the
  saw's cut). Walls are tiled by what the room is: wet
  rooms floor to ceiling, kitchens on the splashback between counter and wall cabinets (each
  stretch of counter up to the cabinet over it, 60 cm where there is none). No
  floor tiles under a bathtub or the parts of fitted joinery standing on the floor or over a
  stair's void, no wall tiles behind a
  bathtub below its rim, unless asked. The count adds the reserve for breakage, boxes when their m² is given,
  adhesive by tile size, grout by the joints' volume, spacers, and the waterproofing of wet
  rooms (named so, or with a bath or a shower on their storey): the floor, a skirt up the
  walls and the walls of the shower or bath up to 1.8 m. Cells no wall crosses are counted
  without clipping, so small tiles count fast. The editor saves the shopping list as CSV.
- Skirting: `quantities` with `what=skirting` and the "Rodapé" tab of "Quantitativos…" count
  the skirting of the rooms along their walls. It stops at a door's casing (or at the jamb
  when there is none), at built-in joinery and kitchen units down to the floor, a built-in
  dishwasher or oven, a bathtub, a shower tray or a stair; it runs on behind loose furniture —
  sofas, beds, wardrobes, chests —, and the joints of a run longer than a board go behind
  them whenever that costs no extra joint. A doorway with no door gets skirting round its
  reveal, counted once for the two rooms. Boards of any length are cut with the offcuts of one
  room serving another. Fitted systems get their inside and outside corners, connectors,
  left and right end caps and clips; mitred ones the extra stock of every outside corner cut
  at 45° and cartridges of adhesive. The editor saves the shopping list as CSV.
- Door trim: `quantities` with `what=door_trim` and the "Guarnições e batentes" tab of
  "Quantitativos…" count, for every door of the rooms (each once, at the opening's own size),
  a casing on each face of the wall a room sees it from — two legs and a head, mitred or with the head across
  the legs, standing a small reveal off the frame — and, where the wall is deeper than the
  door frame (7 cm by default), jamb extensions ripped to the width it lacks from the
  narrowest board that covers it (10, 15 or 20 cm by default; boards side by side past the
  widest). Casings and extensions are cut from their lengths (2.2 m by default) with the
  heads from the legs' offcuts where they fit, and a piece longer than the length sold is
  said. Doorways with no door are trimmed too when asked. The editor saves the shopping list
  as CSV.
- Curtains and blinds: `quantities` with `what=curtains` and the "Cortinas e persianas" tab of
  "Quantitativos…" count, for every window of the rooms, a rod running 15 cm past it each
  side but never past its wall, fixed to the ceiling or above the window, in the shortest
  length sold that covers it (made to size past the longest), with a bracket every 150 cm;
  curtains and a sheer falling to the floor or below the sill, the fabric the rod times the
  fullness (2 and 2.5 by default) in a pair of panels with side hems — cut along its length
  when it is as wide as the drop, as sheers are, else in widths of the drop with header and
  hem —, heading tape and a hook every 10 cm; and, when asked, a blind to each opening, over
  it with an overlap or inside the reveal. The editor saves the shopping list as CSV.
- Paint: `quantities` with `what=paint` and the "Pintura" tab of "Quantitativos…" count the
  walls of the rooms from the floor (or a height asked) to their ceiling, following a slope,
  less doors, windows, doorways and built-in joinery (a wardrobe stands on a painted wall),
  the room's half of every window reveal and doorways all through, and the ceilings measured
  on the slope less a stair's void; bathroom and laundry walls are left to their tiles. Each
  paint takes its coats at its coverage (two at 10 m² a litre by default), a coat of primer
  under both, 5 % lost, and the litres are bought in the mix of cans sold that leaves least
  over (10, 5, 2.5 and 1 l; the 18 l lata, 3.6 l galão and 0.9 l quarto in Brazil). The editor
  saves the shopping list as CSV.
- Screed and concrete: `quantities` with `what=screed` and `what=concrete`, and the
  "Contrapiso e concreto" tab of "Quantitativos…". The screed covers each room's floor inside
  its walls, less a stair's void, 5 cm by default: in bags of ready mix by their consumption
  (20 kg a m² a cm, 25 kg bags) or mixed on site from cement and sand (1:3, the dry volume a
  third over the wet; 50 kg cement bags in Brazil), with a separating film turned up the
  walls, an edge strip round every room and, when asked, a mesh. The concrete is the whole
  home's: each storey's slab as thick as the storey says, under its rooms out to the walls'
  outer faces less stair voids, the columns (round ones too) and footings drawn, and beams
  when they are concrete (the catalog's beam is a timber rafter as often); with what mixing
  it on site takes (1:2:3, 350 kg of cement a m³) and the steel each kind of element usually
  holds. The editor saves the shopping list as CSV.
- Masonry: `quantities` with `what=masonry` and the "Alvenaria" tab of "Quantitativos…" count
  every wall of brick or block of the home along its centerline at its mean height, less the
  doors, windows and doorways in it: the units by the wall's construction (ceramic bricks of
  9, 14 and 19 cm, concrete blocks of 14 and 19 cm; a wall with no construction set is taken
  as brick as thick as its core, its plaster set aside, and marked so), each unit's face with
  its joint, 5 % broken; the mortar filling the joints through the core, in bags of ready
  mortar or cement and sand on site; and a lintel over every opening and a sill beam under
  every window, 30 cm past each side. Walls of drywall, concrete, glass or wood are not laid
  and their area is given apart. The editor saves the shopping list as CSV. The window's tabs
  wrap onto a second row on a narrow window.
- "Resumo", the first tab of "Quantitativos…": every count's shopping list in one — the
  wallpaper rolls, the stretch ceilings, tiles, skirting, door trim, curtains, paint, screed
  and concrete, and masonry — each made with its own tab's choices and rooms, lines of nought
  left out, saved as one CSV with the count each line comes from.

### Changed

- "Quantitativos…" (Planta menu) is one window for every count of what to buy, a tab each:
  "Papel de parede", "Marcenaria" (the cut list, as "Lista de corte…" had it) and
  "Instalações" (the electrical and plumbing points and line lengths the "Quantitativos"
  button of the projects bar showed in a dialog). "Lista de corte…" and that button open it
  on their tab.

## [3.4.1] - 2026-11-26

### Fixed

- The Apple silicon build links again: the Metal bridge's `@available` checks call
  `__isPlatformVersionAtLeast`, which lives in clang's runtime library, and the release binary
  now links it. 3.4.0 shipped no macOS Apple silicon download because of it.

## [3.4.0] - 2026-11-26

### Added

- Fronts are cut from their own board: a cabinet takes `board` (the carcass: `MDP` for
  particleboard, `MDF` by default), `front_board` and `front_t` mm (the doors, drawer fronts and
  blind panels), and `cabinet_run` gives the same to its cabinets and to the filler panels among
  the fronts, keeping them when a wall is filled again. The cut list then lists and lays out each
  board on its own sheets: MDF 19 fronts apart from an MDP 18 carcass. "Armários na parede…"
  chooses them too, and offers the next wall the boards of the last one.
- "Armários na parede…" hangs lift-up flaps on a wall row ("Portas basculantes"), as
  `cabinet_run` does with `p.lift`.
- "Lista de corte…" in the editor (Planta menu): the desktop app cuts its own kitchen. It lists
  the boards of the storey's joinery (the cabinets made with "Armários na parede…", and groups
  drawn by hand with board parts) by material, with the sheets each takes, the edge banding and
  the hardware, and saves it as CSV, or as DXF or SVG with the boards laid out on sheets. The
  workshop's sheet size, saw kerf and trim are set in the window. The storey's list is gathered
  by one function, `newera_joinery::gather`, that the `cut_list` tool reads as well.
- The cut list lays boards out on the workshop's own sheets: `sheets` gives `[length, width]` mm
  by the start of the board name (`{"*": [2800, 2070]}` for 2800 × 2070 mm chipboard, `{"MDF 6":
  [2440, 1220]}` for one board only, the longest match wins), `kerf` the saw blade (default 4 mm)
  and `trim` the factory edge cut off each side of a sheet (default 0). `cut_list` and `export
  what=cut_list` both take them, and a read already answers how many sheets each board takes.
  Without them the layout is the one it always was: 2750 × 1830 mm panels, 3200 × 1900 mm stone,
  2400 × 1200 mm gypsum and 3000 × 300 mm slats; `*` leaves those three on their own sheets.
  Boards larger than their trimmed sheet are listed once each in `oversize`, as
  `"<part> <W>x<H> (<board>)"`; they are still drawn cut to the sheet and counted in `sheets`.
- The window speaks Ukrainian: pick "Українська" in Help → Language, or let it follow a
  `uk_*` system locale (`NEWERA_LANG=uk`) or a browser set to Ukrainian. Every label, the
  catalog and the materials are translated, and so are the Linux desktop installer, the
  browser editor's loading and failure messages, the web viewer and the plan viewer an AI
  client shows.
- Counts on screen agree with their number where the language needs it: Ukrainian says
  "1 стіна", "2 стіни", "5 стін" in the home's summary, the catalog, the video and the
  ergonomics capacity line.
- `layout` finds doors, drawers and appliance doors that run into something while they open
  (`opens_into`): a door whose handle meets the wall beside its hinge, a drawer pulled into the
  handle of the corner cabinet, a fridge hinged against a wall, a washer's porthole swung into
  the wall or the tall cabinet beside it, an oven, dishwasher or dryer door that drops onto a
  piece in front of it, a wall cabinet's lift-up flap that rises into something hung over it or
  into the ceiling. Closed, nothing touches, so no other check saw it. A door sweeps its width
  around the hinge to 90° and stands past the hinge side by its thickness and handle, a drawer
  comes out by its slide, a washer's porthole turns about a hinge standing 4 cm off its face to
  135° (measured on a 60 cm machine: 45 cm out half open, 30 cm past the side fully open, clear
  of a niche 4 cm deep), a flap lies flat at its hinge line (the bottom edge dropped, the top
  edge lifted) and reaches out by its height (an appliance's door, about 82% of the machine: a
  dryer 85 cm tall drops about 70 cm), meeting what stands in the quarter turn on the way. A
  doorway in the wall beside a door is room to swing into; the wall under a window is not.
  Joinery fronts say how they open (an `opens` property on
  each door and drawer front, with the handle's stand-off: `hinge-left`, `hinge-right`,
  `porthole-left`, `porthole-right`, `drawer 45`, `flap-down` or `flap-up`), and a fridge,
  freezer, microwave, front-loading washer, oven, dishwasher or dryer from the catalog opens the
  way such appliances do. A flap that lifts past the ceiling of its room meets the room; a piece
  already through the ceiling is `above_ceiling`'s.
- The review asks for room to load a washer or a dryer, not only the 50 cm NBR 15575-1 keeps in
  front of it: a washer's porthole (45 cm) and 45 cm more to crouch in front of it, 90 cm in all; a
  dryer the 74 cm its door drops into, since it is loaded from beside the door. Set in a passage,
  the machine opens and cannot be used, and says so. Below 50 cm the finding cites the standard;
  past it, common practice.
- `joinery` cabinets take `door: lift`: one flap across the front hinged at its top, pulled by its
  lower edge, with cup hinges and a pair of lift-up fittings in the hardware, and a note when it is
  too tall (over 80 cm, a bi-fold fitting) or too wide (over 120 cm) for one leaf, or sits on a
  plinth under a countertop. `cabinet_run` takes `p.lift` on a wall row: every door module and the
  cabinet over the fridge get a flap, a blind corner keeps its hinged door.

### Fixed

- On a tablet (768 px wide) the site's top bar no longer runs past the screen: below 900 px the
  GitHub button with its star count leaves the bar, and the menu's plain GitHub link takes its
  place, as it already did on a phone.

### Security

- The MCP library `rmcp` moves to 3.11.0: before 3.9.0 its HTTP clients read a server's answer
  into memory with no limit, so a hostile MCP server could exhaust the memory of the app
  (RUSTSEC-2026-0462). `url` moves to 2.5.9, which no longer overflows the stack on nested
  `blob:` URLs (RUSTSEC-2026-0592).

## [3.3.0] - 2026-11-02

### Fixed

- On Linux the running window shows the app's own icon in the dock and groups with its launcher,
  on X11 and Wayland: the window names itself `io.github.leandrodaf.newera`, the id the menu
  entry, the AppStream metadata and the Linux packages use, instead of its title.
- The Linux tarball opens on Ubuntu 22.04, Debian 12, Fedora 36 and newer: it is built on the oldest
  Ubuntu GitHub runs (glibc 2.35) instead of the newest. The 3.2.0 one asked for glibc 2.43 and
  failed to start on Ubuntu 24.04 with `GLIBC_2.43 not found`.
- In English, Spanish and French the editor no longer shows its own defaults in Portuguese: the
  first tab reads "Version 1" (not "Versão 1"), a new project "New home", and the list of
  pieces names catalog items in the window's language ("French door", not "Porta-janela").
  The file keeps what it held; a name somebody typed is shown as typed.
- A shared link to the browser editor (`3dneweraai.com/app/`) shows a card with a title, a line
  about it and a picture of the editor, instead of a bare address. So do the viewer, the
  connector, pricing and the legal pages; a test keeps every public page that way.
- The connector page (`/connector/`) opens in the visitor's language, with the PT · EN switch the
  pricing and legal pages have. It always opened in Portuguese, with the English text below it.

### Added

- The desktop catalog lists the model library beside the built-in pieces, so a model published
  once is placed by hand like any sofa — found by the search, put in the middle of the plan with
  one click, at the size and with the photos, measurements and edits it was approved with —
  instead of imported from its file again. An entry goes under a built-in section when its
  `category` names one (`bedroom`, `Quarto`, `Bedroom`), under a section of its own otherwise, and
  under "My library" with none; `icon` gives its row a picture. `edit_library` takes both, and a
  new version keeps the last one's. The list is read again when the window comes back into focus.
- A library entry keeps the height above the floor it was published at (`elevation` in
  `asset.json`): a wall cabinet or a hand dryer placed from the library, by hand or with `place
  model=library:<name>`, goes up to where it hangs; `elev` in the call still says otherwise.
- A press kit at `/press/`, in English and Portuguese: the project in one paragraph, key facts,
  the demo video, high-resolution images made in the app and the logo, free to use in coverage.
- A page for people looking for a Sweet Home 3D alternative (`/sweet-home-3d-alternative/`): what
  carries over (`.sh3d` projects, the way of working), what is new, and a side-by-side table,
  linked from the FAQ in every language and listed in the sitemap.
- A snap for Ubuntu's App Center and the Snap Store (`sudo snap install newera`): each release packs
  its Linux build into one and, once the store credentials are set, publishes it to the stable
  channel, where snapd keeps every install up to date. The `newera` command and `newera mcp`
  work from it as from the tarball.
- Linux packages on every release, next to the tarball: `newera-linux-x64.deb` (Debian, Ubuntu,
  Mint, Pop!_OS: `sudo apt install ./newera-linux-x64.deb`), `newera-linux-x64.rpm` (Fedora, RHEL,
  openSUSE) and `newera-linux-x64.AppImage` (any distro, one file that runs as it is). The `.deb`
  and the `.rpm` install the `newera` command, the menu entry, the icons and the `.newera` file
  type, and uninstall cleanly.
- The Linux app's store listing (AppStream metadata, read by GNOME Software, KDE Discover, the
  Ubuntu App Center and Flathub): five screenshots with captions, categories, keywords in four
  languages, the brand colors, release history and links to the code, help and donations.
- A Flatpak manifest for Flathub (`packaging/flatpak/`), so GNOME Software and KDE Discover can
  list the app: it builds from source with no network, exports the menu entry, icons, metadata and
  the `.newera` file type under the app's id, and a check builds, installs and runs it.
- The landing page shows the demo video: an AI designs a café from scratch, live, over MCP. It is a
  poster and a link until someone presses play, so the page loads nothing from YouTube before
  that, and the embed is YouTube's no-cookie one.

## [3.2.0] - 2026-10-27

### Added

- A Microsoft Store package: each release also carries `newera-windows-x64.msix`, the package
  the Store signs and publishes, with `newera` on the PATH for MCP clients and `.newera` files
  opening in the app; the release sends it to the Store when its credentials are set.
- The desktop app says when a newer release is out: at launch it asks GitHub for the latest
  release, and the status bar links to it ("Nova versão 3.2.0 disponível"). Installed copies kept
  running old versions without knowing.
- At every launch, on the desktop and in the web editor, a dialog asks for support: it explains
  that the AIs using the tool send more reports and suggestions than there is time and money to
  fix, links to Buy Me a Coffee and invites issues and pull requests on GitHub.
- `update` takes `into` on a door, the same point `place` takes: the door turns to swing into that
  side, hinged on the same jamb. A door placed opening the wrong way had to be deleted and placed
  again.

### Changed

- Crash reports from the released builds now name the function and line where the program
  crashed. Each release uploads its debug files to Sentry; the downloads stay stripped and the
  same size.

### Fixed

- A paste with nothing readable on the clipboard is really no longer reported as an error: the
  clipboard writes through the `log` crate, and the check saw every such line under the target
  `log` instead of its own. An MCP client that hangs up before its answer is sent, and a Vulkan
  driver that fails to start while wgpu tries the next backend, are no longer reported either;
  all three stay as breadcrumbs.
- Hiding a roof no longer refits the walls and panels fitted to it: they were cut and split
  as if the roof were gone. Hiding is a display change; editing or deleting the roof still
  refits them.
- A render (`render_plan`, `render_3d`, `render_photo`, `edit_video`) is no longer cancelled
  because the client did not answer a ping within 10 s. Pings are still sent to keep the session
  alive, but a render stops only when the client cancels it, disconnects, or a photo passes its
  `max_s`.
- `cabinets` with a `sink_w` under 60 or a `cooktop_w` under 58 no longer closes the program:
  the cutout was kept 30 cm (29 for the cooktop) from each side of a cabinet narrower than that.
  It now goes to the middle of such a cabinet.
- `embed z=` into a cabinet hung on the wall is the height above the room floor, as the tool
  says: a microwave asked at 160 cm in a cabinet at 150 cm sat 160 cm above the cabinet's base,
  past its top. The item now sits on the niche that is built, and the reply's `bottom` is that
  height above the floor.
- `place` with `wall` and `at` but no `along` puts the piece at the point projected onto the wall,
  kept far enough from the ends for it to fit. It used to ignore `at` and centre the piece on the
  wall, so a door asked for near a corner came out in the middle.
- `update h_end`, `update level` and `update opacity` are said as changes. The compact rows a
  write is compared on had no wall height at its end, no storey and no piece opacity, so these
  writes were applied but answered as if the element already had the values. Reads now show
  `h_end` on a sloping wall and `opacity` on a piece that has one, and a move to another storey
  is named as `level` in the reply.
- `place` with `defaults={unit:...}` (or `stretch`) no longer hands them to the catalog items in the
  batch. Every catalog piece was refused with `unit and stretch are for model=<file>`; now only the
  items that import a model take them, and an item that sets them itself is still told.
- `fit_roof` fits a wall to the roofs over its own storey, whichever storey is selected. A
  double-height wall on the ground floor under a roof drawn on the floor above came out 245 cm
  too low — the roof's heights from the upper floor were applied from the ground floor — and
  with the ground floor selected it found no roof at all.
- A `create` that welds wall ends gives the ids it created as they are in `structuredContent`.
  The `welded=` list after them was read as more ids (`"w2.a→[965.0"`, `"580.0]"`), so a client
  reading the fields got ids that do not exist. `welded` is now its own list, one entry per end.
- A light's `z` outside 0..1 in `place` or `update` is refused with "z is a fraction of the piece's
  height (0 = bottom face), not cm". A height in cm such as `z:268.5` was clamped to 1 without a
  word, and the source landed on the top face of the fixture.
- A `render_plan` or `render_3d` asked for while another render runs waits for its turn instead of
  being refused with "A render is already running"; an agent drawing two views at once got one
  and an error. `render_photo` and `edit_video`, which take minutes, are still refused while
  another render runs, and the descriptions say one render runs at a time.
- A scene too big for one GPU buffer (over 256 MiB of vertices or indices: a large project with
  detailed models) no longer closes the editor. The device asks for the largest buffer the GPU
  takes, and a scene larger than that goes up and is drawn in parts.
- `layout` no longer says a roof slope blocks a window or door under it when the slope passes
  above the opening's head: a tilted plate was judged by its whole height range, from eave to
  ridge, instead of where it actually is over the opening.
- Moving a wall takes its doors and windows with it. They stayed where the wall had been,
  standing in the air, and a door moved together with its wall was pulled back to the old
  place. `update` of a wall's `a`/`b` keeps each opening at the same distance from the start,
  inside the wall; one that no longer fits is left where it was and named in the reply
  (`openings_left=`).
- An imported model with a side under 1 cm keeps it: a shelf 8 mm thick comes in 0.8 cm deep. Every
  side was raised to at least 1 cm, so thin panels, plates and knobs grew; only a side with no
  thickness at all (a plane) is now given the least size, 0.01 cm.
- `cabinet_run room=` takes the room's name as well as its id (`room=Cozinha`), in any case and
  with or without accents. A name was refused as an invalid id.
- `cabinet_run room=` puts the cabinets on the face of the wall the room is on, looked for just
  past the wall, and the notes say which face (`Frentes para Cozinha (r1): no lado de w5 voltado
  para [250, 40]`). The side used to be the one toward the room's centroid, which in an L-shaped
  room lies past its own inner walls: the run came out on the far side, outside the room. A room
  on neither face of the wall is refused.
- A door or window only cuts the walls of its own storey. The same wall drawn again upstairs,
  right over it, was opened too, and could be named the opening's wall in `home` and `measure`.
- A refused `place` no longer uses up ids. The pieces it would have placed took their numbers anyway,
  so after a refused batch of three the next piece came out `f4` instead of `f1`, and an agent
  that had planned its ids found them shifted.
- `layout` checks a solid drawn as an outline by its outline, not by the rectangle around it:
  a shelf drawn turned 10.5° along a sloped wall, or a countertop notched around a wall corner,
  was reported `in_wall` because its bounds reached into the wall. Overlaps between pieces use
  the outline too.
- An `elev` a ceiling piece does not keep is said. A downlight or presence sensor given `elev`
  goes back onto the ceiling, and `update` answered that it "already had the values asked for"
  while it sat 27 cm higher; `place` said nothing. `update` now lists it under `overridden`
  (`elev 240 snapped to the ceiling at 267`) and `place` adds a line per piece after its ids.
- `show_plan` in a client with no viewer (Claude Code, a CLI) no longer answers with the whole plan
  as SVG — 150 to 330 thousand characters the client refused or spilled to disk. The drawing goes
  only to a client that declared the MCP Apps extension (`io.modelcontextprotocol/ui`) when it
  connected; any other gets the one-line summary and the editor link.
- `update` of one end of a wall (`a` or `b`) no longer moves the other one: only the ends given
  are welded onto a wall they nearly touch, and the reply lists each one it moved
  (`welded=w14.b→[615.7,448.7]`), as `create` does. The end left out could be pulled several
  centimetres with nothing saying so, or the change come back as `unchanged`.
- `update` takes `layer` on a label or a line, as `home` shows it there: `electrical`, `plumbing`, or
  empty for the architectural plan. It was refused as a field that does not apply, so a note or a
  line drawn on the wrong project could not be moved to the right one.
- A door hinged on the right (`hinge_right`) has its handle on the left in 3D, away from the
  hinges, as the plan swing shows. The 3D handle always stayed on the right.
- An export to `.glb` or `.obj` holds every storey of the building. It held only the storeys up to
  the one selected in the editor, as the 3D view shows them, so exporting with the ground floor
  selected lost the floors above. `export` now lists the storeys it wrote (`levels=…`); a storey
  hidden on purpose stays out.
- `edit_model action=material` with both an image (`mat:img:…`) and a `color` draws the image
  tinted by the colour. The colour replaced it and the material came out flat. A colour alone
  still repaints the file's own image.
- `update` takes `pts` on a solid drawn from an outline and redraws it there, as `create` would; it
  was refused, and the only way to reshape a slab or a deck was to delete it and draw it again. A
  wall takes `pts` as its two ends (the same as `a` and `b`), and more points are refused saying
  that more walls are drawn with `create`.
- Changing the size or place of a piece inside a group made with `arrange` says to take it out with
  `arrange ungroup` and group again, instead of "belongs to the group", which the group did not
  take either.
- A wall that starts a step aside from an L corner — carrying on from one of its walls a few
  centimetres off the corner's line — no longer has its end pulled into the corner and its
  long faces drawn sloping. It meets the wall it touches as a T.
- `export` to `.png` says the size it wrote (`ok plan.png 2048x1536 px`). A side past 2048 px was
  cut down to 2048 with only `ok <path>` in reply; now the reply also gives the size asked and
  the limits, and `w`/`h` say they are 64..2048.
- `edit_model action=material` refuses an image it cannot read (`mat:img:…` with a wrong path
  or a broken file) and names the full path it looked at, changing nothing. It answered ok and
  the material was drawn without its image.
- Two rooms that follow their walls no longer turn into copies of each other when the wall
  between them is moved away. The first takes the space; the other keeps the outline it had,
  and the reply names it (`rooms_kept`) so it can be deleted or redrawn.
- Adding a storey below the ground floor (`edit_levels add elev=-300`), or changing a storey's
  elevation so another becomes the lowest, no longer moves the ground floor's walls, rooms and
  pieces onto it. What was drawn before any storey existed belongs to "the lowest storey"; it is
  now given that storey by name, in the same step, before the lowest one changes.
- `file save` says what it did to the images and models it bundles: the big JPEGs it stored
  recompressed (name, bytes before and after; the originals are untouched) and the files the
  project refers to that were not found and were left out. It answered a bare `ok` either way.
- A checkpoint set before the project was opened is no longer reverted to. Its place in the undo
  history was saved, but the history was not: after reopening, `history` called it "0 changes
  ago" and `edit_history revert` undid whatever had been done since. `history` now marks it
  `restorable` false and revert refuses it with nothing changed; checkpoints set in this session
  work as before.
- `cabinet_run p.sink=null` (or `cooktop=null`) takes the sink out of the run: the bowl set into
  the old countertop brought it back every time. A sink or cooktop asked for in the call moves
  the bowl or cooktop already there instead of being overruled by it.
- A sink or cooktop asked for where another wall's run turns the corner keeps its place: that run
  is planned again and stops short of it and of the room to open its doors, and stays so when
  either wall is planned again. The sink was pushed along or lost to a blind panel, and a stretch
  the corner panels took whole said "não cabe no vão de -61 cm"; that case is now an error
  naming the cabinets in the way.
- A solid outline or profile enclosing under 1 cm² is refused saying how much it encloses and that
  coordinates are cm (`encloses 0.98 cm²; … metres ×100?`), instead of "needs at least 3 points
  enclosing an area", which did not say the points were read as centimetres.
- `create` names the walls it drew shorter than they are thick (`short=w1`), the mark of a plan
  typed in metres, so the reply says so before the rest of the plan is built on it.
- A `measure` probe through a door or passage no longer reports the wall there: where the
  opening covers the whole height probed (`z`, 0–200 by default) the wall is free floor. Wall
  beside the opening, a lintel or a window sill inside that height still count.
- The first storey `edit_levels add` makes in an empty project is the only one. An empty
  "Térreo" was created beside it, at the same elevation, and the reply named only the storey
  asked for. Over a plan already drawn, the ground storey made for it is still added, and `edit_levels` now names both
  (`ids=lv1,lv2`, and a line saying which holds what was drawn).
- `edit_levels` says that storeys belong to each plan version: with several versions, its reply
  names the one it changed (`storeys are per version: this changed v=4 only`), and its
  description says a change applies to the active one.
- A countertop changed with `joinery` (shorter, with its cutouts moved) keeps the real sink and
  cooktop set into it in their cutouts: they kept their distance from the countertop's middle,
  so cutting 76 cm off one end moved the cooktop 38 cm off its hole. One whose cutout is gone
  stays where it stood, and the reply says so.
- Brick given a colour (`brick #fbfaf7 25x7`) is drawn as painted brick in that colour: even
  bricks with shadowed joints. Its strong light-and-dark tones and light mortar turned a white
  brick wall into grey mottle. Brick with no colour is unchanged.
- A joinery build resized with `update` (`d=60 h=45`) keeps that size when it is changed again
  with `joinery` (`p.color`): it was rebuilt at the size its parameters remembered. The reply
  notes the sizes it took; a size given in the change still wins.
- An unknown wall `type` is refused with the list of wall types there are, instead of a pointer
  to the `materials` tool.
- `glass` (on `place` and `update`) lists its four kinds in the schema, so a client can offer them
  and check them before the call.
- The schemas say what agents got wrong: `v` is the index of a plan version in `variants`
  (0-based), not a revision; `render_3d` `yaw` and `pitch` do not go with `piece`; and `fixed`
  marks a piece built-in, not locked in place.
- A cabinet's, run's or sofa's `color` takes `#rrggbb` as well as `[r,g,b]`, as `handle_color`
  already did: `p.color="#d8d2c6"` was refused as an invalid type.
- A cooktop embedded in a countertop counts as the kitchen's cooking zone whatever it is named:
  the review read embedded items by their Portuguese names, so a `Варочная панель` set into the
  stone left the kitchen "missing" its cooktop. Embedded items are now read by what their host
  says they are, however deep in the group, and catalog `cooktop` and `sink-bowl` pieces count
  as a cooktop and a sink.
- `update` resizing a group and renaming one of its parts in the same call resizes the parts
  too, in either order: they kept their old size and place, and with the rename first the resize
  also undid the rename.
- A group made with `arrange` faces the way its largest piece does, with its box measured that
  way: a wardrobe facing -x grouped with its nightstands made a group at 0° that was reported as
  `turned` against what it holds, and a box wider than the pieces.
- On macOS the editor no longer closes while a file dialog is open (open, save, export, import,
  photo, video, a finish image). The dialog used to wait for its answer inside the frame that
  opened it, and an event that arrived meanwhile closed the program. File dialogs now open as a
  sheet on the window (a dialog of their own elsewhere), and the window keeps drawing until the
  answer comes.
- An editor that closes at launch because of its graphics driver no longer does so on every
  launch: if the last launch closed before it drew, the next one tries the next graphics backend
  of the system (on Windows Direct3D 12, then Vulkan, then OpenGL; on Linux OpenGL) and keeps the
  one that works until the next version. `WGPU_BACKEND` still chooses by hand. A GPU lost while
  the editor is open is now named as such in the crash report.

### Security

- Dependencies updated past the open advisories: `zip` 9 (archive extraction through symlinks,
  SUID bits), `rustls-webpki`, `webpki-roots` and `webpki-root-certs` (distrusted emSign
  intermediates) and `ctutils` (non-constant-time comparisons). Also `glam` 0.34, `rmcp` 3.5,
  `tokio` 1.53.3, `serde_json`, `schemars`, `sha2`, `uuid` and `winresource`.

## [3.1.0] - 2026-10-01

### Added

- Radiators in the catalog: `radiator-60`, `radiator-100` and `radiator-120` (panel, 10 cm deep,
  50 cm tall) and `convector-100`, hung 15 cm off the floor and found by `radiador`,
  `radiator`, `aquecedor`, `heater`, `convector` or `hvac`. A radiator under a window had to be
  drawn as a generic solid, with no place in counts.
- `create exact=true` keeps every wall point where it was given. Otherwise wall ends that nearly
  touch a wall are still pulled onto it, and the reply now lists each one it moved
  (`welded=w14.a→[615.7,448.7]`). Walls traced from measured pixels came back with ends moved
  and nothing saying so.

### Fixed

- The editor no longer closes at launch on older Intel Macs (macOS 12): wgpu's validation of
  indirect draws builds a compute pipeline the Metal compiler there fails on, which lost the
  device. Nothing draws indirectly, so the check is off (`WGPU_VALIDATION_INDIRECT_CALL=1` turns
  it back on).
- A wall meeting a stepped junction — the end of a wide pier beside its axis — no longer shares
  that junction and gets a sloping long face in the plan.
- `catalog cat=<unknown>` answers with the categories there are instead of an empty list.
- A paste with nothing readable on the clipboard is no longer reported as an error.

## [3.0.0] - 2026-09-29

### Added

- A plugin as heavy as a modeler declares `limits` in its `plugin.json` — `heavy`, `threads`,
  `memory_mb`, `nice`, `timeout_s` — and they are applied to its process: on Linux it is pinned
  to that many cores, its memory is capped and its priority lowered, and it gets
  `NEWERA_THREADS` for the program's own thread flag (Blender's `--threads`). A heavy plugin
  runs alone, sharing one slot with photo renders, so the machine's budget is not multiplied by
  every caller. `run_plugin` answers the peak memory and processor time it used (read from
  `/proc`; not measured elsewhere), the limits applied and those the system could not apply.
  An external modeler ran with whatever affinity and priority the agent remembered to set.

- A model library, apart from projects: `edit_library action=publish` keeps a piece's model —
  with the files it names, its product photos and measurements, unit, size, brand, page, notes on
  what changed and how faithful it is — as the next version of an entry, never changed after;
  `library` lists entries and versions. `place model=library:<name>` (or `@<v>`) puts one in any
  project with its photos and measurements, at the size and in the unit it was published with,
  and `edit_model replace file=library:<name>@<v>` goes back to an older one under the same id.
  The library is on the desktop only (`NEWERA_LIBRARY`, or the config folder). Reusing a chair
  meant finding its files again, and its photos and checks stayed in the study's folder.

- `render_photo` answers for the machine it runs on: `estimate=true` gives the thread budget
  (half the cores, at most four, one render at a time) and the work — pixels, rays, triangles,
  images, memory estimated from their sizes — without rendering, and says that time,
  temperature and power are not measured; `threads` lowers the threads it may use, `max_s`
  stops it past a deadline with nothing changed, and `cancel=true` stops the one running.
  `sessions` shows the render running (`tool`, seconds, phase, progress, threads). An agent
  could only pick a quality and a size, and a render already running was a refusal to wait on.

- A piece keeps photos and measurements of the product it reproduces, with where they came
  from. `edit_model` `action=reference` adds a photo (`file`, `view`, `part`, `source`, `note`;
  `remove`, `clear`), which travels with the project; `render_3d piece=… ref=i` puts it beside
  the model, drawn from the photo's side and part. `action=measure` keeps a product size
  (`dimension`: `width`, `depth`, `height` or `<part>.height`; `cm`, `source`, `confirmed`), and
  `model id=…` lists each against what is drawn, warning when they differ by more than a
  centimeter — a seat at 49.5 cm checked apart from the chair's overall height. Photos had to
  be downloaded and compared by hand, and a size's source and meaning were not kept.

- `render_3d` `piece=<id>` draws that piece alone — no walls, rooms or other pieces — seen from
  its own front, back, left, right or top (`aerial` is three-quarter), with `zoom`; the same call
  frames the same view wherever the piece stands. `part=<name>` frames one part of its model,
  such as the tip of an arm. Checking a chair against its photos meant a stored camera by
  coordinates, with the armchair next to it in the edge of the picture.

- A piece with a heavy imported model can have a lighter file for afar: `edit_model`
  `action=lod` (`file`, `beyond` cm from the camera, default 400) draws it in the 3D view, the
  previews and photos when the camera is farther than that, in the same box, its materials and
  parts answering by the same names; `detail=always` holds the detailed file for a close review,
  and exports and top views always use it. The lighter file travels with the project, and one
  that cannot be read leaves the piece drawn in full. `model` says where the triangles go — `cost {tris,
  heaviest [[part, tris, %]], copies, in_project}` — and warns when a model over 50,000
  triangles has no lighter file. The Ares chair's weave was 69 % of its 89,718 triangles, and
  nothing said so.

- A texture's alpha can cut holes: a glTF material with `alphaMode: MASK` (and its
  `alphaCutoff`), or an MTL whose `map_d` is its color image, has holes wherever the image's
  alpha is under the cutoff — in the 3D view, the previews and top views, and photos, where
  rays and sunlight pass through them — and is seen from both sides when the file says so (an
  MTL mask always is). Exports keep it: GLB as `MASK`, OBJ as `map_d`. A cane weave had to be
  modeled strand by strand: 62,256 of the Ares chair's 89,718 triangles.

- `edit_model` `action=part` hides, moves (`offset`, cm: x across, y to the front, z up) or
  resizes (`scale`, about its center) one named part of an imported model — the back cushion
  alone, the arms where they were — and `clear` puts it back. Every view draws it that way, and
  `model id=…` lists the parts as drawn (a hidden one marked `hidden`, and left out of
  `check=clashes`), so seat and arm heights read on their own. Moving one cushion meant a new
  file.

- `edit_model` `action=material` changes one material of an imported model by the name `model`
  lists — `color`, `mat` (an image over it), `repeat` (its texture scale: 2 draws the image at
  half size, the piece unchanged), `clear` — in one undo step. Per-material overrides existed
  (a Sweet Home 3D import brings them) but no tool could set one, and a weave drawn too large
  could only be fixed in the file.

- `place model=…` takes `unit` (`m`, `cm`, `mm`, `in`) for the file's numbers, and the piece
  keeps it for `model` and `edit_model`. The unit was only guessed from the size — under 20 units
  meters, over 2000 millimeters — so a 5 cm knob drawn in centimeters came in 5 m wide, and an
  800 mm chair 8 m tall. When the guess makes a piece smaller than 10 cm or larger than 4 m, the
  reply says so. A glTF whose numbers are not meters, as the standard says they are, is warned
  about too.
- A model placed with one or two of `w`/`d`/`h` scales evenly, keeping its proportions; sizes that
  would stretch it unevenly are refused unless `stretch=true`, and then the reply gives the
  scale on each axis. Asking a chair for its height stretched it.

- `model` `check=clashes` finds the parts of an imported model that pass through one another —
  a cushion through a rail — with the triangle pairs, a point where they cross and how deep, in
  cm of the piece; surfaces that only touch (a cushion resting on the frame) are not a clash,
  and `tol` sets how far one has to pass the other. It also counts faces with no area, and says
  what it did not look at (a part wholly inside another, clearances, flipped normals, open
  meshes). The check had to be a script in Blender.

- An imported model keeps its named parts — OBJ objects and groups, glTF nodes — and `model`
  lists them: `[name, triangles, min, max, materials]`, in cm of the piece (x across, y to the
  front, z up), with `part=<words>` to keep only some (`braco`). A repeated name gets `#2`. The
  names come from the file, so they are the same after saving and reopening. The chair was one
  lump: telling the left arm from the right, or the seat cushion from the back, meant opening
  the file in another program.

- `edit_model` `action=replace` puts a new version of a model file in placed pieces in one undo
  step, keeping each piece's id, position, angle, storey, size (`size=natural` takes the file's),
  finish, material overrides, names and links; `every=true` does it for every piece on the same
  file. The new file is read first and nothing changes when it fails; `rev` refuses the change
  when the plan moved on since the revision it was prepared on. The reply names the version
  loaded (bytes and a hash), the overrides that no longer match a material the file uses, a kept
  size that stretches the new file unevenly and what the file does not draw. A new version was
  `place` then `delete`: two pieces in one spot between the calls, a new id, and whatever the
  person had set on the old one lost.

- `model` reads what an imported OBJ/glTF/GLB became: the unit taken for its numbers (and the
  numbers themselves), its natural size, triangles, each material with its color, image and
  triangle count, and warnings for what is not drawn as the file says — a material library or
  texture not found, normal, roughness and opacity maps, an alpha mask, emission, an extension,
  animations. Given a placed piece (`id`), it also says the scale per axis and warns when the
  piece is stretched unevenly. `place model=…` adds a line per model with such warnings, and
  importing from the window says them in the status bar: "it loaded" read as "it looks right",
  and finding out why a chair came in gray meant reading the importer.

- Win armchair and Ares cane chair in the living and dining catalogs, with
  product dimensions, orientation, model metadata and bundled textured models. Models
  and their textures travel with saved projects; placement uses the existing catalog
  and MCP tools. Product proportions are preserved when resizing.

### Changed

- **Breaking for clients that validate output schemas:** `render_photo`'s output schema no
  longer requires `mimeType`. `estimate=true` and `cancel=true` answer in text (JSON), not
  with an image, so a client that required `mimeType` on every reply must accept both.

### Fixed

- A glTF/GLB model keeps its textures. The importer read positions, normals and the base color
  factor only, so a chair whose wood and fabric were images inside its GLB came in as flat gray
  and white, and the way out was re-exporting it as OBJ. It now keeps each material (its name, the
  base color image and, for `BLEND`, its alpha) and the texture coordinates of the set the image
  uses; images inside the GLB or in data URIs are read like any texture file, and one next to a
  `.gltf` is found by its URI, `%20` and all — a URI that would leave the model's folder
  (`..`, an absolute path, a scheme) is refused, for buffers as well. The materials keep their names, as an OBJ's do,
  so a per-material override (from a Sweet Home 3D import) finds them.

## [2.0.0] - 2026-09-28

### Added

- `ergonomics`, `electrical`, `plumbing` and `lighting` take `level`, the storey to review, as
  `layout` and `home` already did. They reviewed only the storey shown in the editor, so an agent
  had to switch the person's view to review another floor, and a review of the upper floor, left
  shown, quietly became the review of the house. The storey shown is left as it was.
- `render_3d` takes `level`: a storey draws it and the ones below, `all` draws every one. It drew
  what the editor showed — the selected storey and those below — so the same camera rendered the
  stair's landing without the floor above it when the ground floor happened to be selected, and
  checking the connection meant switching the person's view.
- A flight of stairs built by hand is a stair: `update(role="stair")` on the group or the solid
  that draws it opens its hole in the floor of the storey it climbs to, as the catalog's flight
  does. Before, only the catalog's did, so a staircase of drawn treads and landings meant cutting
  the upper room's outline around it by hand.
- A `rules` tool answers what a review checks against — the NBR 5410, 16264, 5626 and 8160
  tables behind `electrical` and `plumbing`, what each `check_layout` problem means, how
  `ergonomics` scores — and the same texts are resources, `newera://rules/<topic>`.
- The MCP tool surface keeps its own rules as it grows, as tests (`docs/MCP-TOOLS.md` lists
  them): a byte budget per tool that only goes down, names that say whether a tool reads or
  writes, descriptions that neither order the model around nor name a tool that is not there,
  choices typed as enums, unknown arguments refused, and a BM25 tool search over the surface
  that must keep finding the right tool for 82 requests agents make.
- A project says which country and state it is in — `set_home(country=…, region=…)`, beside
  the city it already had — and that decides which codes judge it. A project in the United
  States is reviewed against the IRC 2024 (room areas and sides, ceiling heights, daylight, the
  clearances in front of fixtures, hallways), the IRC and NEC kitchen outlets and ICC A117.1
  for a wheelchair; what those codes leave unsaid is still measured by the Brazilian standards,
  as a reference.
- Rooms named in English — "Bedroom", "Kitchen", "Powder room" — are recognised by every check,
  electrical, plumbing, lighting and Wi-Fi included; before, nothing recognised them.
- Review findings can be said in English, and the window shows them in English when it speaks
  anything but Portuguese. What they are accepted by does not change.
- Installing and uninstalling are counted, per system: the three installers post one event to
  `3dneweraai.com/ping` saying which operating system and architecture, whether the app came
  from a published release or was compiled on the machine, and whether this was the first
  install. They draw the installation id the app then uses, so an install and the first run are
  one installation in the count and not two.
- Crash reports from builds that carry no DSN — what compiling the app yourself gives, unless
  `NEWERA_SENTRY_DSN` is set for the build — now reach Sentry through `3dneweraai.com/ping/sentry`, which signs the envelope with the DSN the
  site holds. Those crashes were seen by nobody before.

### Changed

- **Breaking: the MCP tools have new names, and some are one tool now** (59 → 53, the server
  instructions list them all by what they are for). A read is a noun and the tool that changes it is
  `edit_<noun>`: `get_home` → `home`, `set_home` → `edit_home`, `check_layout` → `layout`,
  `trace_background` → `background`, `fill_lighting` → `edit_lighting`, `checkpoints` → `history`.
  `new_home`, `open_home` and `save_home` are `file` with `action`; `undo`, `redo` and `checkpoint` are
  `edit_history`; `split_wall` and `merge_walls` are `edit_walls`; `set_background` and `trace_walls`
  are `edit_background`; `export_plan` and `export_cut_list` are `export` (`what=cut_list` for the
  cut list). The skills, the hosted service and the browser tab speak the new names; an agent that
  calls an old one is told the tool does not exist.
- The tool list an agent reads on every conversation is a quarter smaller (149 KB to 113 KB): the
  reviews' descriptions say what they answer and point to `rules` for the tables, output schemas go
  out without their field descriptions, and defaults that only restate absence are left out. The
  descriptions use the words people search with, so a tool search finds the right tool for all 86
  requests in the test set, and the first three hold it for 96.5 % of them (90 % before).
- A tool that refuses a call answers inside the result (`isError`) on the desktop and `newera mcp`,
  as the hosted service and the browser tab already did, so the agent reads why and tries again
  instead of a client showing a protocol error to nobody.
- Every tool refuses an argument it does not have, by name and with what it takes instead —
  before, forty of them dropped it in silence, so a misspelled `dry` wrote. An argument given with
  an action it does not belong to (`dx` with `rotate`) is refused the same way. Every choice
  (`action`, `kind`, `view`, `quality`…) lists its values in the schema, and `dry`, `fixed` and
  `facing` say what they take when given something else.
- How much a standard obliges depends on where the project is: an ABNT standard is an error in
  Brazil and a warning in Miami, and the IRC the other way round. Electrical, plumbing and
  railing findings follow the same rule, so NBR 5410 no longer accuses a project abroad.
- The lighting reply cites the table each reference value comes from — NBR 5413 or
  NBR ISO/CIE 8995-1 — instead of both every time.
- The usage count no longer needs a secret inside the binary: it goes to the site's own
  endpoint, which holds the Google Analytics secret and forwards it. Releases were being built
  without that secret, so nothing was counted at all; and a build from source counted nothing by
  design. Both now count the same.
- The count says the country Cloudflare already knows from the connection, and the visitor's
  address is not passed on to Google.
- A debug build and CI count nothing and report nothing, which is what the missing secret used
  to accomplish by accident.

### Fixed

- A door, a point or a cabinet put on a wall now stands on that wall's storey. Before, `place`,
  `joinery` and `cabinet_run` put it on the storey shown: a door given a ground-floor wall while
  the upper floor was selected was made upstairs, loose and opening nothing, and an outlet on
  that wall was refused as having no wall to hold it. Fixed points are also judged against the
  walls and ceilings of their own storey.
- `layout(level="all")` no longer lists every piece that stands over another on the storey
  below. Pieces of two storeys were an overlap wherever their plans crossed — a sofa downstairs
  and a bed upstairs, a roof over the furniture — which buried a real problem under hundreds of
  `cross_level` rows with no height shared. They are now one only where they share height in the
  building (storeys drawn at the same elevation, a piece reaching into the storey above), and
  the extent's z is that shared height.
- `ergonomics` judges a bathroom as a bathroom. A bowl set into a vanity — a "cuba" — was read as
  a kitchen sink wherever it stood, so a bathroom with a countertop and a bowl, or a double vanity,
  was reviewed as a kitchen (the five work zones, 366 cm of counter) and still said to have no
  basin. A bowl in a bathroom is now a basin; a bathroom or a laundry is never reviewed as a
  kitchen; and the cabinet under a vanity asks the basin's 40 cm in front, not a kitchen's 85.
- `ergonomics` counts the whole house for what it says of the house. Beds, bedrooms, bathrooms,
  seats at the table and wardrobes were counted on the storey shown only, so reviewing the upper
  floor of a house said there was no seat at the table and no bathroom — and advised adding them.
  `capacity` and the occupancy findings now add up every storey being designed.
- A glass sliding door lights and airs its room in `ergonomics`, as the French window already
  did. The catalog's `door-sliding` is drawn with glass leaves, but only windows were counted, so
  a living room opening onto its balcony through a 220 × 220 cm glass door was said to have no
  window.
- `edit_lighting` keeps every fixture it places whole inside the room. It kept only the centers
  inside, so in an L-shaped room a column of the grid could fall a few centimeters from the inner
  corner's edge and the fixtures there crossed into the next room (`layout` then called them
  `outside_rooms`). A fixture now stands at least half its diagonal off every edge.
- A guard in front of a window no longer blocks it in `layout`. A bar railing, a glass
  balustrade or a balcony closure was measured by its box, as if it were a solid panel, so a
  landing guard across a stair window came out as `blocks_window`. Guards are now left out, like
  plants and glass already were.
- `home` says a piece's finish, as `mat`, in the words `place` and `update` take it. It said a
  wall's and a floor's, never a piece's, so a finish set on a cabinet front could not be read back
  to check it had taken — and a dry run of a new finish answered that nothing changed.
- A finish that is only a color — `mat:"#c8b89a"` on `place`, `update` or a solid — paints the
  piece. It was stored as a finish the 3D does not draw (a piece draws a pattern or an image), so
  the call was accepted and nothing changed on screen; it now sets the piece's color, unless a
  `color` is given in the same call.
- An item set into joinery — a sink bowl, a cooktop, an oven — takes its own `color`, `mat` and
  `opacity` in `update`. It was refused like a board the host builds, so repainting a bathroom
  meant leaving the bowl as it was or changing the countertop around it. The item is carried whole
  when its host is rebuilt, and its finish with it; the host's own parts still refuse.
- `layout` says a group outside every room once. Each of its parts was a row, so a facade panel
  of 42 slats was 43 `outside_rooms` rows next to the four parapets; a group partly outside still
  names the parts that are.
- `plumbing` reads a bowl by the room it is in. Every "cuba" was a basin — a 40 mm branch, one
  fixture unit — so the kitchen sink was asked for a basin's drain and no grease trap, and the
  laundry's bowl the same. A bowl in a kitchen (or a gourmet area) is now a kitchen sink, 50 mm and
  a grease trap as NBR 8160 asks, and in a laundry a laundry sink; in a bathroom, and anywhere
  else, it is still a basin.
- `plumbing` names each fixture with its own article: "a pia de cozinha", "a máquina de lavar",
  "a banheira" — it said "o" for all of them — and a missing cold-water point reads "não tem de onde
  receber água", which agrees with either. Keys, and acceptances given before, are unchanged.
- `ergonomics` lets a washer, a dryer or a dishwasher stand under a countertop with a sink in it.
  A countertop was measured by its box, which reaches the floor, and one with a sink cutout no
  longer counted as the cabinetry things go under — so the laundry's washer and dryer, set under
  its counter, were each an error, "ocupa o mesmo lugar", with nowhere to move. A countertop is now
  its slab; a piece that reaches into the slab still clashes with it.
- A tall cabinet in a kitchen is its storage in `ergonomics`' five work zones. A joinery cabinet
  taller than 1.5 m is read as a wardrobe (for its doors' clearance), which the zones did not count,
  so a kitchen with a 235 cm pantry tower was told storage was missing.
- `embed` cuts the wooden top of the cabinet under the stone too. A bowl or a cooktop set into a
  countertop got its hole in the stone, but the joinery cabinet below kept a whole top, so the
  render showed the board through the bowl and no check noticed; each one had to be cut by hand
  with `top_cutout`. The cabinets it cut come back as `cut_below`, in the same undoable step; one
  whose top already has a cutout elsewhere is left alone and named in the notes. `cabinet_run`
  cuts the tops of its sink and cooktop cabinets the same way.
- `place` with several items says every one it refuses, and that nothing was placed. It stopped
  at the first refusal, so a batch of lights with two misplaced ones took two calls to learn about
  both, and the refusal did not say whether the others had gone in. A single item is refused in the
  same words as before.
- `home` gives `elev` for every piece off the floor. It left it out when it matched the catalog's
  default, which `catalog` does not say, so a LED strip placed without `elev` — 140 cm up, for under
  a cabinet — read as if it were anywhere, and a profile meant for the ceiling was found hanging in
  the render instead.
- The catalog's straight flight keeps its steps a step high when it is resized. It always had 16,
  so one resized to a 1.31 m landing, 2.24 m deep, climbed in 8 cm risers on 14 cm treads, in 3D
  and in plan. Its risers now follow its height, the fewest that keep each at most 18 cm (NBR 9050
  asks 16 to 18): 8 of 16.4 cm there, and still 16 at the catalog's 2.8 m.
- The ceiling under a stair's void is open. A stair climbing to the storey above opened its hole in
  that storey's floor, but the ceiling of the room it climbs from stayed closed over it — in 3D, to
  the lighting and to the ceiling checks — so seeing the stair from either floor meant turning that
  room's whole ceiling off. The same void is now cut from it.
- `annotations(stale=true)` reads a size written in meters as meters when it says so. "Piscina —
  7,40 × 3,00 m" was taken for 7.4 × 3 cm — a group was read as meters only when every number had
  a fraction — and reported stale against its own 740 × 300 cm. A unit written after a group (or
  onto its last number) now says how to read it: `m` meters, `cm` centimeters, `mm` millimeters
  ("600 × 600 mm" was read as 6 m).
- `ergonomics` measures a TV from the seats that can watch it. It took the nearest sofa or
  armchair whichever way it faced, so a reading chair beside the TV, its back to it, was "121 cm
  from a 56-inch TV" while the sofa facing it sat at a comfortable 3.1 m. Seats turned away from the
  screen are left out.
- An empty total is 0, not -0.0: `electrical(action=circuits)`'s `total_va` with no circuits yet, and
  `lighting`'s `lm`, `W` and W/m² for a storey or a room with no light — the sum of nothing in
  floating point is negative zero, and it went out as such.
- The hosted service listed tools it then refused — the video, the scanned plan — and a browser tab
  listed feedback and the plugins, which need a desktop. Each place now lists only what it runs, says
  so in one place for all three (`newera_mcp::surface`), and gives server instructions that name every
  tool it offers by what it is for; a tab sends its own through the relay.
- Tool descriptions that told agents something untrue: `electrical` promised that `wifi` writes
  the access points' standard (only `edit_electrical` does), `render_3d` listed two of its seven
  views, `open_home` called its required `path` optional, and `check_layout` left `backwards`
  out of the problems it lists. A doc comment meant for a function sat on the dry-run type and
  was sent, 583 bytes of it, in three tools' schemas.
- São Paulo's minimum room areas and sides no longer judge a project that says it is in another
  city, and the São Paulo state kitchen minimum no longer judges another state.
- A building code picked under "Código de obras" in the desktop is kept when the project is
  saved; it used to be forgotten.

## [1.10.0] - 2026-09-26

### Changed

- The paid plan is supported through Buy Me a Coffee instead of Paddle, whose
  verification a seller in Brazil could not get through. The account page sends people to
  the Buy Me a Coffee membership page and the webhook (`/billing/buymeacoffee`) follows
  the `membership.*` and `recurring_donation.*` events. A cancelled membership keeps the
  plan until the end of the period already paid for, as before.
- What ties a payment to an account is the address it was paid with, not an id carried
  through the checkout: Buy Me a Coffee's page takes nothing of ours along. The support
  page shows the account's address and asks for it, and an address with no account yet
  gets the one a sign-in link would have made.
- Closing an account no longer stops the charges: Buy Me a Coffee gives a seller no way
  to cancel a membership. The account page says so before and after closing, and the
  plan stops here either way. The warning counts the subscriptions left from Paddle too,
  which used to be cancelled through an API this no longer holds a key for.
- A support button, in Buy Me a Coffee's yellow, at the left of the bar on the site, at
  the right end of the editor's tool bar — desktop and browser — and on the account
  pages. It follows the language around it; the membership is charged in US dollars
  wherever it is pressed. Too narrow for words, the editor's becomes one more button the
  size of the tools beside it, with the cup alone, and the tools scroll underneath rather
  than pushing it off the edge.
- The pricing, terms, refund and privacy pages show one language instead of stacking two.
  They pick it the way the home page does — `?lang=`, then what was last chosen, then the
  browser — and carry a PT/EN switch. Both texts stay in the page for a reader without
  JavaScript and for a crawler, and the tab's title follows the language too.
- Those four pages name the project's maintainer rather than a company, and no longer
  claim a merchant of record: Buy Me a Coffee is a platform, not a reseller, so the
  seller is whoever maintains the project and the tax is theirs. Prices are stated in US
  dollars, the currency actually charged — Paddle's localised checkout is gone.
- Documentation for contributors, in English: a rewritten README, a docs index,
  `docs/STANDARDS.md` (was `NORMAS.md`), `docs/DISTRIBUTION.md`, and `SECURITY.md` and
  `CODE_OF_CONDUCT.md` at the root. `make` lists its targets in English.
- The example plugin is `examples/plugins/room-areas` (was `plugins/quadro-areas`), in
  English. Showcase images have English file names.
- The review bot reads its rules from `.coderabbit.yaml` in the repository instead of a
  dashboard nobody outside the org can see: clippy treated as a build failure, the
  `newera-mcp` tool shapes treated as a public contract, and outside contributors
  allowed to talk to the reviewer on their own pull request.
- A prose-only change no longer runs the whole CI. Editing a README, `docs/` or an issue
  template used to spend eighteen minutes across seven jobs to prove that Markdown still
  compiles. Markdown runs a Docs workflow instead — markdownlint against rules the
  repository carries in `.markdownlint-cli2.jsonc`, spelling, and the relative links
  between pages, so a renamed page cannot quietly orphan the link to it. `make docs-lint`
  runs the same three locally. A licence file runs nothing at all, having nothing any of
  the three can check. The plugin's own Markdown is exempt from the exemption: the Format
  job validates every `SKILL.md`.
- `main` is protected: a pull request with its checks green is the only way in, force
  pushes and deletion are refused, and history stays linear. The path filtering that
  skipped prose moved out of the workflow triggers and into a `Changed paths` job, because
  a required check that never reports blocks a pull request forever while a skipped one
  counts as a pass. `scripts/changed-kind.sh` decides, and proves itself against a table
  of cases on every run.
  A single `CI` and `Docs` check speaks for the jobs behind it, because a matrix job that
  is skipped reports once under its unexpanded name and the per-OS names would never
  arrive on a prose-only run.

### Removed

- Internal planning notes and launch material from `docs/`, personal helper scripts,
  and the `packaging/` snapshots of 1.7.0; releases generate the winget and Homebrew
  files themselves.

### Fixed

- The ground no longer shows through a doorway. A floor stopped at the inner face of the
  walls around it, so the band under a wall belonged to no room and the grass showed
  through wherever a door or a passage cut the wall away. Floors now run under the walls
  they touch: to the middle of a wall with another room behind it, where the two floors
  meet as they do at a real threshold, and through to the far face of a wall with nothing
  behind it.
- A long name no longer pins the side panel open. A plan note a paragraph long
  ("AÉREOS: 80 geladeira + 106 cozinha…") made the panel as wide as itself and the drag
  handle could not bring it back. Names are cut short with an ellipsis and shown in full
  on hover, and a click on a name now selects its row instead of selecting the text.

## [1.9.2] - 2026-09-24

### Changed

- mcp.3dneweraai.com, opened in a browser, goes to 3dneweraai.com instead of a blank
  "not found".

## [1.9.1] - 2026-09-24

### Changed

- The paid plan is sold through Paddle instead of Polar, which cannot pay out to a seller
  in Brazil. The account page opens Paddle's checkout (`/billing/checkout`), shows the
  price in the buyer's currency, and "Manage subscription" opens Paddle's customer portal.
  Closing an account stops the charges at the end of the paid period.
- The site has a pricing page and a refund policy (full refund within 14 days), and the
  terms name the seller and Paddle as the merchant of record.

## [1.9.0] - 2026-09-24

### Added

- Every tool declares an output schema, and every answer carries `structuredContent`
  laid out from what it already says: a JSON object as it is, a list under `rows`, an
  `ok rev=N ids=…` line split into its fields, an image as its type. The text the tools
  answer is unchanged.
- Every argument of every tool says what it is, nested shapes included.
- The MCP handshake names the server's icon, description and website.
- The plugin points at the hosted server (mcp.3dneweraai.com), so it works with nothing
  installed; `3d-new-era-ai-desktop` keeps the local app and its live window.
- A public page at 3dneweraai.com/connector/ says how to add the hosted server to Claude
  and ChatGPT.

### Changed

- Every hosted tool declares the OAuth scheme it needs, and sign-in accepts the
  `offline_access` scope ChatGPT asks for to stay signed in.

### Fixed

- With the walls down or cut away in the 3D view, what is held up from the floor stays
  however close to a wall it stands: a worktop on its cabinets, a desk top on its frame,
  a vase on the worktop and a cabinet's own top board used to vanish with the wall. Only
  what hangs on a lowered wall goes now, and whatever rests on it.
- The site's one-click buttons and legal links are big enough to tap.

## [1.8.0] - 2026-09-24

### Added

- The plan shows up inside the chat: `show_plan` opens an interactive viewer (pan, zoom,
  a 3D view on a click, "open in the editor") in clients that speak MCP Apps — Claude,
  ChatGPT, VS Code and others.
- Every tool says whether it only reads or changes the plan, with a title, so an AI
  client runs reads without asking and asks before each change. Reads and changes are
  separate tools now: `cameras`/`edit_cameras`, `levels`/`edit_levels`, `video`/
  `edit_video`, `variants`/`edit_variants`, `checkpoints`/`checkpoint`, `plugins`/
  `run_plugin`, `disciplines`/`edit_disciplines`, `electrical`/`edit_electrical`,
  `plumbing`/`edit_plumbing`, `lighting`/`fill_lighting`, `annotations`/
  `edit_annotations`, `trace_background`/`trace_walls`, `cut_list`/`export_cut_list`;
  findings of every review are accepted with `accept`, and who lives there is kept with
  `set_home(people=…)`.
- `newera mcp` (stdio) edits the plan in the open window when the editor is running;
  `--standalone` keeps a project of its own.
- One-click installs: `newera-mcp.mcpb` for Claude Desktop in every release, a plugin
  with skills for Claude Code, Codex, Cursor and Gemini CLI, and buttons for Cursor, VS
  Code and LM Studio.
- Accounts at mcp.3dneweraai.com: sign in with an emailed link, and Claude, ChatGPT and
  other AIs reach your editor tab at one fixed address, with no secret to paste. With no
  tab open they work on projects kept in your account, and exports come back as links.
- Privacy policy and terms of use on the site.

### Changed

- The editor's AI link comes back by itself, at the same address, when the service
  restarts.
- A project opened by link (`?project=`) opens even when the tab had work of its own to
  restore.

### Fixed

- The AI link no longer stays on "connecting" forever when the relay refuses a tab.
- `show_plan` said "-0 m²" for an empty plan.

## [1.7.0] - 2026-09-24

### Added

- Axes in the top right corner of the 3D view, as in Blender. Click a ball to look at the
  house from the front, back, left, right or top; drag the disc to orbit. The top view
  reads like the plan, x right and y down.
- Walls in the 3D view can come down to show the rooms: up, cutaway (the walls between
  the camera and a room drop to 40 cm and follow the camera as it turns) or down.
  Ceilings, roofs and the doors, windows and pieces hanging on lowered walls hide with
  them. Three buttons in the toolbar and the View menu switch it.
- `render_3d` takes `walls=cutaway|down` to draw the same way, so an agent can see the
  furniture of a room from the side.

### Fixed

- The selected tool and the AI button in the toolbar no longer change size when the
  pointer goes over them, which nudged the buttons beside them.

## [1.6.0] - 2026-09-21

### Added

- Every catalog item is marked with its front and back, and with whether its back belongs
  on a wall (bed, sofa, wardrobe, toilet, TV), stands free (armchair, chair) or has no
  front at all. The catalog tool lists it, and a test keeps new items from going unmarked.
- `place` takes `facing` (`+x`, `-x`, `+y`, `-y`, a point or an element id) instead of an
  angle, and its reply says where each front ended up. A piece whose back belongs on a
  wall, placed beside one with no angle, turns its back to that wall.
- `check_layout` reports `backwards`: a sofa, bed or toilet facing the wall its back
  belongs on, with the angle that turns it around.
- `catalog_faces` example renders every catalog item from the front and from the back.

### Fixed

- Pendants, spots, LED panels and ceiling points stay on the ceiling the 3D draws — flat,
  sloping or under a roof — through every edit, storey height change and project load.
  A pendant keeps its shade height and its cord takes the difference.
- Recessed spots set into the slab are no longer reported as above the ceiling.
- The editor's WebGL notice names the real cause on Chrome for Linux, where WebGPU ships
  turned off, and says how to turn it on.

### Changed

- rmcp 3.4.0 (`ServerConfig`), clap 4.6.7, and current GitHub Pages and Wrangler actions.

## [1.5.0] - 2026-09-20

### Added

- Browser image and video rendering in disposable workers, with progress, cancellation,
  time estimates and resource limits based on device capabilities. The page and MCP
  connection remain responsive while rendering; only one heavy render runs at a time.
- The AI robot control has its own toolbar group after Frame, preserving connection
  colors and activity feedback.
- Layout feedback for blocked door approaches, tall furniture and hoods in front of
  windows, and unused kitchen corners. Compact countertop appliances are distinguished
  from tall obstructions; unused corners are reported without automatic rearrangement.
- Explicit room use independent of room names, scoped architectural review, and MCP
  controls for flat or wall-following ceilings with preview and undo support.
- Confirmed browser recovery snapshots, downloadable project backups through MCP, and
  structured diagnostics that remain available after a fatal WASM error.
- Rated LED emitters for coves and shadow gaps, cabinet countertop cutouts, and a reviewed
  project with presentation views in `docs/projects/upper-west-side-revisao.newera`.

### Fixed

- MCP plan rendering no longer uses native filesystem paths in the browser. Scene buffer
  uploads avoid the mapped-buffer failure reproduced on WebGPU in Linux CI.
- Render workers receive referenced model dependencies instead of all imported files.
  Compressed textures are checked against decoded-memory budgets before allocation.
- Native MCP rendering stays responsive to transport keepalives and cancels abandoned work.
  Video duration reflects the encoded frame count, including short clips.
- Catalog body finishes preserve glass, metal, fabric and other secondary materials;
  explicit colors apply consistently. Bathroom basin interiors are visible through the
  countertop and cabinet openings.
- Model and plan-image caches refresh after source, texture or renderer changes. Cached
  PNG files are published atomically so readers cannot open a partially written image.
- Rendering and ceiling checks share the declared ceiling surface, including sloping
  walls, gables, partial roofs and storey elevation. Grouped lights retain their optics
  and respect source visibility in photos.
- Tilted box heights and roof fitting use transformed geometry. Wall fitting follows low
  eaves without producing spikes through the roof. Volume checks detect edge collisions
  with furniture, walls and door regions; joinery runs clip obstacles to the full height
  and depth band instead of probing only its center.
- Hosted opening measurements use the wall frame; explicit furniture orientation selects
  the correct wall face. Architectural warning acceptances stay independent when grouped.
- Browser CI tests isolate Chrome ports and profiles and clean up child processes.

### Scope

- The reviewed project is a separate artifact; the bundled browser demo has not been
  replaced. Remaining design and automation work is documented in
  `docs/AI-WORKFLOW-AUDIT.md`. Architectural feedback is not engineering certification.

## [1.4.3] - 2026-09-18

### Added

- In a browser the MCP comes up on its own. An editor whose point is that an AI drives it
  should not ask for a switch to be found first: a window wide enough to be somebody's
  desk is reachable the moment it opens, at the address it had last time. A phone is left
  alone — the address is of no use where there is nowhere to paste it.
- The browser opens on a home worth looking at: a corner classic seven of the kind the
  Upper West Side is full of — 164 m² with the gallery running the length of it, living
  and dining to the north, the bedrooms and the service wing to the south, furnished
  down to the lamps, with every room lit to the lux its use asks for and five points of
  view saved to walk through. It was drawn with the program's own tools over MCP, and
  the layout check passes on it.

### Fixed

- **The address stops being invalidated.** It is the tab's own from now on: the room is
  kept in the browser and asked for again on every connection, so switching off and on,
  reloading, closing the tab for the night — or the relay restarting under it — all give
  back the same address. What is registered in an AI client once goes on working.
- The commands the panel hands out no longer fail with "already exists": `claude mcp add`
  refuses a name it already has, and anybody who installed the app has one, so the line
  removes it first.
- The panel is one screen again: the state and its address, the clients as tabs with the
  line to copy under them, and the calls as they land — no numbered steps between
  somebody and the thing they came for.

## [1.4.2] - 2026-09-18

### Added

- The AI has the loudest button in the window: a pill at the head of the top bar that
  says which of three things is true — nothing can reach this window, waiting for your
  AI, or the name of the one that is connected — and pulses as it works. Not on a phone,
  where the row has no room and the status bar already says it.
- The panel behind it was rebuilt around three cards: where the window stands (with the
  address in a well of its own and one button to copy it), the three steps with the
  clients as chips and the command in its own block, and the last calls as a clean list.

### Fixed

- A reload no longer costs the connection. The tab writes down the room it holds and
  walks back into it when the page opens, so the address already pasted into an AI client
  keeps working; the relay holds a room a quarter of an hour for its tab to come back,
  and a room that is gone is forgotten rather than pointed at.

## [1.4.1] - 2026-09-18

### Fixed

- The browser's MCP address stopped answering after a couple of quiet minutes: what
  sits in front of the relay closes a WebSocket that says nothing for about a hundred
  seconds, and from the outside that looks exactly like a tab that went away. The tab
  is pinged every thirty seconds, so an address lasts as long as the tab does.

## [1.4.0] - 2026-09-18

The editor answers to an AI from a browser tab, with nothing installed, and is
usable on a phone.

### Added

- Your AI can drive the editor **in a browser, with nothing installed**. A tab cannot
  listen on a port, so it holds a connection outwards instead: switch the MCP on in the
  AI panel (or Ctrl+Shift+M) and the tab gets an address to paste into Claude Code, Codex,
  Cursor or anything else that speaks MCP. A small relay (`newera-relay`, in this
  repository) passes the calls and stores nothing — the project never leaves the tab, the
  address stops answering the moment it is switched off or the tab is closed, and one
  room's secrets are useless on another. `render_photo` and `video` are not offered there:
  they run for minutes on a CPU and would freeze the window.
- A place in the window that shows the MCP and proves it works: the **AI** menu and a chip
  in the status bar, a panel with the address, the snippet for each client — with a button
  that registers it for you when that client's command line is installed — a sentence to
  ask, and the last twelve tool calls as they land. The window names the client that
  connected and says each tool as it is used, so a working setup and a typo no longer look
  the same.
- The AI has a place in the top bar: a robot with the name of the thing beside it, lit
  when an agent is connected and pulsing on each call, one tap from the panel that says
  how to bring one. It is the first thing in the row, which is what this editor is for.
- Made for a phone. The editor sets its scale to what the screen can hold and, below 720
  points, shows one thing at a time — catalogue, plan or 3D — with a bar in thumb's reach
  and Ctrl+1/2/3 for whoever has a keyboard; the toolbar scrolls instead of falling off the
  edge. On the site every tappable thing gets the 44 px a thumb actually hits and the small
  print goes up a step. `scripts/mobile-audit.mjs` checks all of it at four real handset
  sizes, and CI fails on sideways scroll, a target too small or text too small to read.
- Every MCP tool can be called without a session (`newera_mcp::call`), which is what lets
  the browser answer for itself; a test walks the server's own tool list and fails if
  anything is unreachable, so the two cannot drift.

- The window speaks Spanish and French besides Portuguese and English: pick one in
  Help > Idioma / Language, or let it follow the system (`NEWERA_LANG`, `LC_ALL`,
  `LC_MESSAGES`, `LANG`, and the browser's language in the web editor) the first time
  it opens. The installers, the Linux desktop entry, the `.newera` file type and the
  macOS bundle speak the four as well.

- A visual identity of its own, taken from the site: a drafting studio in warm
  graphite with one blueprint blue to point with, day and night themes chosen in
  Ver › Tema (or left to the system), technical readouts set in mono, and the plan
  drawn on paper by day and on a lit board by night. Rulers, dialogs and the dimming
  behind them follow the theme; exports keep their own white paper.
- The left panel rebuilt: one search well, bands that open on a click anywhere on
  their line and count what is inside, filter keys per kind of element, and one row
  shape everywhere with the accent down the side of what is selected.
- What is picked on the plan lights up in the panel and is scrolled into view, with
  the band holding it opened.
- The catalog speaks the four languages too: every piece, every wall type and
  every finish is named in the language of the window, a piece dropped on the plan
  is created under that name, and the search finds it by the word on screen.
- The browser editor opens on a furnished demo home instead of an empty sheet, says in
  the visitor's language when a browser cannot start it, and is checked by CI in a real
  headless Chrome: it builds the page, draws a wall with the mouse and loads the viewer,
  failing on anything the page logs.
- It runs where there is no WebGPU: with wgpu's WebGL backend compiled in, a browser
  without WebGPU — Firefox today — falls back to WebGL 2 and still draws the plan and the
  3D view. The page says what happened, since Chrome and Edge are the supported browsers
  and Firefox is not guaranteed, and CI now draws the wall twice: once with WebGPU and
  once without.
- The site header fits a phone: the language switch and the GitHub star count moved into
  the menu instead of pushing the row off the screen.
- Found by search and by agents: schema.org data for the program and the questions,
  hreflang for the four languages, a sitemap, a robots.txt that welcomes the crawlers
  behind AI assistants, and an llms.txt that tells an agent what the program is and what
  it can be asked to do. The site header holds up on a phone, with the sections in a menu
  and the GitHub stars in the corner.
- The site opens in the visitor's own language — Portuguese, English, Spanish or
  French, read from the browser and overridable with `?lang=` or the switch in the
  corner — with the picture descriptions and the link preview to match.
- Full trackpad support: pinch to zoom, two fingers to move the plan or to turn the
  3D view (Shift to slide it), a twist to spin it, and momentum carried through —
  a wheel still zooms, told apart from a glide by how the machine reports it.

- The editor in the browser keeps what was drawn: the project is mirrored into the
  browser's own storage a moment after every change and opened again on the next visit,
  so closing a tab is no longer the same as throwing the drawing away. A test draws a
  wall, reloads the page and fails if it does not come back.
- The site, the editor and the viewer are published at <https://3dneweraai.com> — landing
  page at the root, editor at `/app/`, viewer at `/viewer/` — from one build script, with
  a workflow that puts them on Cloudflare Pages on every push.

### Fixed

- The browser editor stopped loading for anyone who had opened it before: the glue and the
  wasm keep the same names and a cache can hold one half of each build, which does not
  link. Both are stamped with the digest of the build now, so a cache can only ever serve a
  matching pair, and a mismatch that gets through anyway is fetched again past every cache.
- The row of plan versions no longer runs into the discipline, the layers and the storeys
  on a narrow screen: there the three go behind one button, with "compare versions" beside
  them, and the sheets scroll under it.
- Switching the browser's MCP off really closes it: the socket was kept inside the
  state, so a link that had fallen over left nothing to hang up and the old address went
  on answering while a new one was on screen. The socket is held beside the state now and
  closed whatever the state says.
- The console no longer fills with "Unable to preventDefault inside passive event
  listener": the editor's canvas and the viewer say they handle their own gestures, which
  is also what stops a phone scrolling the page while a finger drags the plan.
- The note about WebGL no longer covers the editor's own menus — on a phone that was most
  of the window — and goes on its own after it has been read.

- The window follows the language of the machine it runs on, which made the interface
  tests read English labels on a macOS runner set to `en_US` and fail the whole suite:
  under test it now speaks the language the code is written in, whatever the machine says.

- Dialogs read as part of the program: one width, a titled head, fields grouped under
  mono headings, a body that scrolls instead of running off the screen, and one footer
  with the action filled in the accent and the way out beside it.
- Texts that never had a translation — the tool names in the toolbar and the Plan
  menu, and the status bar lines about opening, saving, exporting and importing —
  now follow the chosen language instead of staying in Portuguese.

## [1.3.0] - 2026-09-16

The electrical, telecom and plumbing projects, checked against the text of the
norms, and a long round of fixes found by an agent working a real 65 m²
apartment through the MCP server.

### Added

- Electrical project: network, TV, Wi-Fi and telecom panel points in the catalog;
  circuits assigned per point or the whole division in one call (MCP `electrical`
  `assign`), a load schedule and the NBR 5410 checks, drawn on the plan with circuit
  numbers and opened from the discipline menu in the editor.
- The supply is suggested by Enel SP's categories (single-, two- or three-phase and its
  entry breaker); the panel is filled in DIN modules with DR, surge protector and the
  spare ways NBR 5410 asks, and says when it does not fit.
- Runs laid the way they are built: along walls, inside the slab or the floor, by the
  cheapest tree from the panel, with their bill of materials (conduit, boxes, wire per
  conductor, cable, connectors), voltage drop and conduit grouping. Cables drawn by hand
  are measured and replaced by the routed run.
- Adhesive flat wiring tape (Eletrofitas) as a way to lay power runs: the model by the
  load and by whether a socket needs earth, refused in wet rooms and over its rating,
  bought as Leroy Merlin kits with codes, prices and splices.
- Wi-Fi access points: coverage per room and band from walls, doors, windows, slabs and
  low-e glass; a suggested placement; standard, PoE, uplink and cable category checks.
- Automation devices (smart relay, smart switch, dimmer, presence sensor, smart lock),
  with their standby load and what each needs (neutral in the box, dimmer load, sensor
  height and reach).
- Outlets built into furniture: pop-up towers (60, 85 and 100 mm), desk boxes and panel
  outlets, modelled in 3D, seated on the top they go into and checked for edge distance,
  room below, sink and cooktop distance and the socket a plug-in tower needs.
- Plumbing project: cold, hot, sewer, vent and gas points; drains as the models they are
  (sizes, flow, fixed in the floor), vent branches routed, gas grilles drawn, and rules
  from NBR 8160, NBR 5626, NBR 13103 and São Paulo's sanitary code.
- Balcony guards told apart: iron railings, glass guards and glass closures, checked for
  height (1,10 m), bar gap (11 cm), laminated glass, and a closure that is no guard; MCP
  `place`/`update` take `glass` and `gap`.
- Lighting, appliances and joinery are layers of the plan, shown or hidden on the plan
  and in 3D; hiding the electrical project hides all of it, lamps included.
- Ergonomics: single beds side by side, accessible tops and beds, gas appliances in
  bathrooms and bedrooms; a fix says what it leaves behind, and two findings that cannot
  both fit say so.
- MCP: `move` takes `to=[x,y]`; `place` copies a piece already in the project;
  `cut_list` reads joinery drawn by hand; a part of a group can be renamed; findings of
  every discipline can be accepted with a reason, and an acceptance that outlived its
  finding is listed, pruned or pointed to the finding that took its place; deleting a
  piece names the labels left pointing at it; `update fixed` declares a piece fixed or
  free-standing when its name does not say.
- Crash reports to Sentry in released binaries, on by default and off from the Help menu.
- Agents can report what a tool could do better, with the whole case.

### Changed

- Every figure and citation was checked against the norm texts: NBR 5410 (lighting load
  by area, kitchen and bathroom outlets, DR, grouping, 4 % drop), NBR 16264, NBR 8160,
  NBR 5626, NBR 13103, NBR 15575-1 annex F, NBR 9050, NBR 14718, NBR 7199 and São
  Paulo's building code (Decreto 57.776) — see `docs/NORMAS.md`.

### Fixed

- A fixed point (outlet, switch, RJ45, Wi-Fi point, drain) is set on its structure —
  wall, ceiling, floor or the top it is built into — never loose in a room, on glass, in
  a door or window span, too close to a frame or inside an appliance; the refusal names
  the nearest free place.
- A piece is classified by what it is, not by a word in its name: a cabinet or countertop
  named after the appliance beside it is joinery, cabinet parts named after the sink are
  not sinks, and "Lavanderia" is no "lava".
- A reply names every change it made, and a change that changes nothing says so with the
  value already there; `update` refuses a field that does not exist.
- Groups resized keep their boards and the face they declare; dimensions held by a part
  follow it; reference numbers stay with their piece; a door nudged along its wall keeps
  its side.
- A painted wall no longer covers the door in it; the load schedule's findings scroll.
- The repository checks out on Windows again (`scripts/aux` was a reserved name there).

## [1.2.0] - 2026-09-15

### Changed

- A rule advises, it never refuses to draw: what the workshop would say travels with the
  drawing in `notes`, and a request that cannot be built as asked builds the nearest thing
  and says so. Only what has no geometry at all fails.

### Added

- The editor says what long work is doing, and it can be walked away from.
- `faces` is read from what was built into a piece (doors, drawer fronts, kick), a
  dimension that holds onto what it marks is measured again on every change, findings carry
  their `weight`, and `dry` can answer `"summary"`.

### Fixed

- An appliance that stopped fitting its niche is reported by `check_layout`.
- Walls join where they touch, not only where they end.
- Light and air cross rooms open to each other and through glass; notes that no longer
  match their piece are reported by `stale`.

## [1.1.0] - 2026-09-15

### Added

- Landing page on GitHub Pages, in Portuguese and English.
- The mark as a real icon set on macOS, Windows and Linux; installers speak the user's
  language.
- MCP answers what an agent actually asks: measure, classify, preview.

### Changed

- The MCP tools moved out of one file into a module per tool, behind a test that freezes
  the tool surface.

### Fixed

- `cargo run -p newera` picks the editor binary.
- Installers find the latest release without the GitHub API.

## [1.0.0] - 2026-09-14

First release: the desktop editor, the browser editor and viewer, the HTTP API and the
MCP server, with everything below.

### Added

- Downloads for Windows, macOS (Apple Silicon and Intel) and Linux on every release, with
  one-line installers that need no administrator: `install-windows.ps1` (Start menu and
  desktop shortcuts, user `PATH`, listed in Settings > Apps) and `install-macos.sh`
  (`3D New Era AI.app`, ad-hoc signed; builds from source when there is no binary).
  Both skip what is already installed, clean up after themselves and register the MCP
  server in Claude Code and Codex. The README shows how to connect Gemini CLI, VS Code,
  Cursor, Windsurf, Claude Desktop and MCP apps for other models. `newera-gui.exe` opens the editor without a console window.

- Smaller `.newera` files: every project is a deflated bundle with compact JSON, and large
  JPEG textures are recompressed once on save (quality 85, at most 2048 px). The showcase
  apartment went from 12.3 MB to 2.7 MB. Plain JSON projects from earlier saves still open.

- MCP `lighting`: lux per room by photometry against NBR ISO/CIE 8995-1; `fill` places the
  fixtures a room needs. Photos get a half-strength white balance and render on half the
  cores by default (`NEWERA_RENDER_THREADS`).

- Smart guides while moving pieces on the plan: edges and centers line up with other pieces,
  rooms and wall faces (dashed lines show what they lined up with), equal gaps between two
  neighbors, and live distances to what is around. Shift turns the magnet off.

- Walls, glass and panels fitted to the roof above them (MCP `fit_roof`, Planta > Ajustar ao
  telhado): under an A-frame a partition is split at the ridge with sloping tops and a glass
  gable becomes a triangle; they keep following the roof in the same undo step.

- MCP `embed`: a sink bowl or cooktop set into a joinery countertop with a cutout sized
  from the real item, or an oven, microwave or other appliance into a cabinet niche (boards
  around it, doors above and below, several niches per tower). The item becomes part of the
  host and follows it through moves, edits and cabinet runs; errors give the size to use.
  New catalog items: cooktop, sink bowl and built-in oven.

- "Armários na parede…" in the editor (Planta menu, one wall selected): base, wall or tall
  row, sink and cooktop positions, front color and drawer units, with a preview of the
  modules before building them. The planning moved into `newera-joinery`, shared with MCP.

- "Ergonomia…" window in the editor (Planta menu): the habitability score and findings for
  the occupants you set, kept current while you edit; a finding selects what it is about and
  its checked fix applies in one click.

- MCP `ergonomics`: a review of the plan for the people who live there (occupants, children,
  elderly, wheelchair, the cook's height). Room to walk beside beds and in front of the stove,
  beds, seats, bathrooms and wardrobes per person, the kitchen triangle and heights, doors that
  hit furniture, ceiling heights, windows, minimum furniture and wheelchair turning space, each
  finding with its numbers, the fix and the Brazilian reference (NBR 9050, NBR 15575-1, IBGE).

- MCP `cabinet_run` fills a wall with cabinets sized for it: the free stretches between
  corners, doors (and their swing), windows, fridge and stove become even modules with no
  useless leftovers — pull-outs for 15–30 cm, fillers below — a drawer unit by the stove,
  countertops, a cabinet over the fridge, a gap for the hood, and blind corner modules where
  two runs meet in an L (the other wall is planned again in the same undo step).

- Joinery for AI-driven design: MCP `joinery` builds modular cabinets, slatted panels,
  countertops with sink/cooktop cutouts, plaster coves with LED, shadow gaps and modular
  sofas from flat parameters, edits them incrementally by id and explains broken workshop
  rules with the value to use; `cut_list` exports CSV and DXF/SVG sheet layouts.

- Plugins (external programs over the HTTP API) and multi-user sessions with presence,
  named cursors on the plan and conflict detection.

- Full editor in the browser on WebGPU (`make web-editor`, `/editor/`).

- Live sun in the 3D view from the compass and hour; labels and dimensions shown in
  3D (dialogs and MCP `in3d`/`elev`/`pitch`).

- Video along the camera path (Catmull-Rom, Motion-JPEG AVI): "Criar vídeo" window
  and MCP `video`.

- English interface (Ajuda › Idioma / Language).

- Web viewer in WebAssembly (`web/`, `make web-serve`).

- Symbol legend for electrical/plumbing; sloping walls, baseboards and elevated
  polylines in 3D.

- Server: token auth for network exposure, SSE revision events, REST commands endpoint.

- Furniture top views on the plan (Ver › Móveis na planta), rendered in the background.

- Photo renderer (path tracing with sun, lamps, glass, denoising): app window and MCP
  `render_photo`.

- Exports: glTF binary and OBJ/MTL 3D models, vector PDF plans at scale.

- `newera-render`: software 3D renderer; MCP `render_3d` and REST `/api/view.png`;
  precise dimension magnet; dimensions by intent over MCP; compacted tool schemas.

- Engineering dimension chains and room reference schedules (tags, sizes, brand/model/
  link) drawn on the plan; MCP `annotations`.

- Electrical and plumbing projects over the plan (disciplines, symbols, line tool,
  quantities, MCP `disciplines`); points of view with visitor camera and MCP `cameras`;
  polyline and label style editing; groups carry their pieces.

- Sweet Home 3D import (`.sh3d`) with a lossless model: polylines, text styles, cameras,
  environment, print settings, furniture metadata, groups, lights, sashes, wall
  cut-outs, level layouts; project bundles (`.newera` ZIP with assets).

- Wall types (drywall, masonry, concrete, glass…) and surface finishes for wall sides,
  floors and ceilings: procedural GPU patterns and image textures at real size; room
  ceilings in 3D; MCP `materials` and `type`/`left`/`right`/`sides`/`floor_mat`/`ceil_mat`.

- Levels: storeys with elevation/height/slab, level selector, faint reference of the
  storey below, stacked 3D with stair openings; MCP `levels`.

- Plan variants as tabs: duplicate (Ctrl+T), switch (Ctrl+Tab), rename, close, compare
  versions; project format v2; MCP `variants`.

- M2 furniture at real scale: parametric catalog (55 items, 3D + plan symbols), OBJ/glTF
  import, catalog panel with search, placement with ghost, rotate/resize handles, doors
  and windows cutting walls, layout checks, furniture dialog; MCP `catalog`, `place`,
  `check_layout`.

- M1 working drawings: background image calibration, arc walls, wall splitting and
  endpoint handles, dimensions, labels, room detection from walls, magnetism with typed
  lengths, rulers, units, selection with move/copy/paste, project files and plan export.
- `newera-draw`: one plan scene for the editor, PNG renders (MCP `render_plan`) and SVG.
- Consolidated, token-lean MCP tools (`create`, `update`, `move`, …).
- UI interaction tests with `egui_kittest`.

- Workspace with `newera-core`, `newera-mcp`, `newera-server`, `newera-app` and the `newera` binary.
- Reversible commands with undo/redo, atomic batches and document revisions.
- Walls, rooms and compass; short typed ids (`w12`, `r3`) and compact `[x, y]` points.
- Desktop editor in the Sweet Home 3D layout: catalog and home tree, 2D floor plan, native 3D view.
- MCP server (stdio and Streamable HTTP) with token-efficient tools; REST `GET /api/home`.
- Wall joins (miters, T/X junctions) and concave room floors, shared by plan and 3D.
- `scripts/mcp.sh` / `make mcp` to call MCP tools from the shell.
- CI for formatting, clippy, tests on Linux/macOS/Windows, MCP smoke test, MSRV and cargo-deny; release builds.

[Unreleased]: https://github.com/3dneweraai/3d-new-era-ai/compare/v3.13.1...HEAD
[3.13.1]: https://github.com/3dneweraai/3d-new-era-ai/compare/v3.13.0...v3.13.1
[3.13.0]: https://github.com/3dneweraai/3d-new-era-ai/compare/v3.12.1...v3.13.0
[3.12.1]: https://github.com/3dneweraai/3d-new-era-ai/compare/v3.12.0...v3.12.1
[3.12.0]: https://github.com/3dneweraai/3d-new-era-ai/compare/v3.11.0...v3.12.0
[3.11.0]: https://github.com/3dneweraai/3d-new-era-ai/compare/v3.10.1...v3.11.0
[3.10.1]: https://github.com/3dneweraai/3d-new-era-ai/compare/v3.10.0...v3.10.1
[3.10.0]: https://github.com/3dneweraai/3d-new-era-ai/compare/v3.9.0...v3.10.0
[3.9.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v3.8.0...v3.9.0
[3.8.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v3.7.1...v3.8.0
[3.7.1]: https://github.com/leandrodaf/3d-new-era-ai/compare/v3.7.0...v3.7.1
[3.7.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v3.6.0...v3.7.0
[3.6.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v3.5.0...v3.6.0
[3.5.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v3.4.1...v3.5.0
[3.4.1]: https://github.com/leandrodaf/3d-new-era-ai/compare/v3.4.0...v3.4.1
[3.4.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v3.3.0...v3.4.0
[3.3.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v3.2.0...v3.3.0
[3.2.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v3.1.0...v3.2.0
[3.1.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v3.0.0...v3.1.0
[3.0.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v2.0.0...v3.0.0
[2.0.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.10.0...v2.0.0
[1.10.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.9.2...v1.10.0
[1.9.2]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.9.1...v1.9.2
[1.9.1]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.9.0...v1.9.1
[1.9.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.8.0...v1.9.0
[1.8.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.7.0...v1.8.0
[1.7.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.6.0...v1.7.0
[1.6.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.5.0...v1.6.0
[1.5.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.4.3...v1.5.0
[1.4.3]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.4.2...v1.4.3
[1.4.2]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.4.1...v1.4.2
[1.4.1]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.4.0...v1.4.1
[1.4.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.3.0...v1.4.0
[1.3.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/leandrodaf/3d-new-era-ai/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/leandrodaf/3d-new-era-ai/releases/tag/v1.0.0
