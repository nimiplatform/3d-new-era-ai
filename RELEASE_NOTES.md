# Release Notes — 3D New Era AI 3.13.1

- Delivered upstream `3dneweraai/3d-new-era-ai` v3.13.1 (Rust/WebAssembly `newera-editor-web`, dual-licensed `MIT OR Apache-2.0`) for Nimi Managed Web and Hosted Web carriers with synchronized 2D/3D architectural CAD editing, true-scale furniture catalog, lossless `.newera` and Sweet Home 3D (`.sh3d`) round-trip, joinery cut lists, ergonomics diagnostics, and bill of quantities.
- Adopted Nimi App Shell 0.28.0, SDK 0.27.1, and App Tools 0.18.1 with canonical session snapshot lifecycle (`snapshot.revoked` / `snapshot.view`), stripped upstream telemetry/analytics, and an optional on-demand AI Floor-Plan Architect (`scene_architect`) generating reviewable `newera-agent` CAD operations.
- Versioned WASM and worker assets cleanly under `_releases/<version>/` for Hosted Web release compliance and automated `wasm-bindgen-cli` bootstrapping in CI.
