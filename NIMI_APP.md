# 3D New Era AI — 2D/3D Architectural Floor-Plan & Home Design CAD Studio

3D New Era AI is the upstream open-source Rust/WebAssembly (`newera-editor-web`, v3.13.1, MIT OR Apache-2.0) architectural home design and floor-plan CAD editor running locally in Nimi Desktop and Hosted Web. Draw 2D architectural floor plans, furnish rooms with true-scale catalog items, inspect live 3D WebGPU/WebGL views, check ergonomics, generate joinery cut lists and bills of quantities, and import or export authentic `.newera` and Sweet Home 3D (`.sh3d`) projects — all locally with zero external server or mandatory account.

## First Steps

1. **Open the bundled demo floor plan immediately** — 3D New Era AI starts locally in guest-preview mode with the upstream sample apartment (`demo.newera`) rendered directly by the Rust `eframe`/`egui`/`wgpu` WebAssembly engine. No sign-in is required.
2. **Design in synchronized 2D & 3D** — Draw and edit walls, rooms, doors, windows, stairs, cabinetry, and true-scale furniture directly in the native CAD viewport. Inspect joinery cut lists, brickwork/tiling/painting estimates, ergonomics diagnostics, and photorealistic renders.
3. **Import and export real `.newera` and `.sh3d` projects** — Use the CAD editor's File menu or open the **AI & .newera** drawer in the bottom-right corner to load existing `.newera` or Sweet Home 3D (`.sh3d`) files and export authentic `.newera` archives that reopen cleanly in both Nimi and upstream 3D New Era AI.

## Optional AI Floor-Plan Architect (Nimi Runtime)

Click the bottom-right **AI & .newera** button whenever you want on-demand architectural co-editing powered by your connected Nimi PC (`scene_architect` slot):

- **Natural-Language Floor-Plan Actions** — Describe layout or furnishing changes (for example, *"Add a bedroom desk and chair in the guest room"* or *"Add a 3.5m partition wall"*). The assistant reads your live `.newera` project summary and generates validated `newera-agent` CAD tool calls (`create`, `place`, `layout`, `modify`, `delete`, etc.).
- **Explicit Review & Apply** — Review the proposed CAD operations before applying them directly to the live Rust `SharedDocument`, or keep editing manually in the 2D/3D canvas at any time.

If Nimi is not connected or the `scene_architect` slot is unconfigured, invoking AI assistance opens Nimi Center to guide setup without disturbing or clearing your active `.newera` project.

## Data & Privacy

- All `.newera` / `.sh3d` floor-plan processing, 3D rendering, and browser auto-recovery snapshots run 100% locally in WebAssembly on your device.
- Upstream Google Analytics, Sentry reporting, and automatic external MCP relay connections are stripped/disabled in this Nimi adaptation (`publisher_direct_external_network: false`).
- Your open CAD project and local browser recovery data belong to you and are never deleted on Nimi disconnect, sign-out, or revocation. Only private AI chat history in the Nimi drawer is cleared on sign-out, revocation, or account switch.
- Only the explicit prompt and active floor-plan summary you submit inside the **AI & .newera** drawer are sent to your configured Nimi Runtime model.

## Limitations

- Requires a browser/webview supporting WebGPU or WebGL2 + WebAssembly (Chrome, Edge, Safari, or Nimi Desktop Electron).
- Desktop-only native file-system MCP server and native AVI video encoding from the upstream Rust CLI binary are not bundled in the browser WASM build; use the built-in browser render worker and `.newera` file export instead.
- Exported `.newera` files do not embed AI provenance watermarks; review AI-assisted architectural edits before construction or publication.

## Help & Upstream Project

- Upstream baseline: `3dneweraai/3d-new-era-ai` v3.13.1 (`3b9bf59`, dual-licensed `MIT OR Apache-2.0`)
- [Nimi fork](https://github.com/nimiplatform/3d-new-era-ai) · [Report an issue](https://github.com/nimiplatform/nimi/issues)
- Upstream repository: https://github.com/3dneweraai/3d-new-era-ai
