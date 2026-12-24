> **Independent Nimi adaptation** of [3dneweraai/3d-new-era-ai](https://github.com/3dneweraai/3d-new-era-ai)
>
> Nimi maintains this unofficial fork. No upstream endorsement is implied. [Report issues with this version to Nimi](https://github.com/nimiplatform/nimi/issues).
>
> Upstream maintainers are welcome to take over the integration. We honor requests to remove it even when the license allows continued use. [Adaptation policy](https://github.com/nimiplatform/nimi/blob/main/OPEN_SOURCE_ADAPTATIONS.md) · [ecosystem@nimi.ai](mailto:ecosystem@nimi.ai)

# 3D New Era AI (Nimi App)

Local-first Interactive 3D Scene & Generative Parametric Model Studio adapted from [3dneweraai/3d-new-era-ai](https://github.com/3dneweraai/3d-new-era-ai) for the Nimi App ecosystem (`managed-web` + `web`).

## Upstream Provenance

- **Upstream Repository**: https://github.com/3dneweraai/3d-new-era-ai
- **Baseline Commit**: `3b9bf59` (`v3.13.1`)
- **License**: Dual-licensed under MIT (`LICENSE-MIT`) or Apache-2.0 (`LICENSE-APACHE`)
- **Upstream Author**: Leandro Ferreira and 3D New Era AI contributors
- **Adaptation Scope**: Pruned upstream Rust native/WASM crates, cloud connector, and static marketing site into a self-contained, local-first React 18 + TypeScript + Vite 6 + Tailwind v4 + Three.js WebGL 3D scene studio persisted in browser `localStorage`, preserving 3D New Era AI's architectural drawing-sheet visual identity, natural-language-to-3D creation ethos, and portable GLB/GLTF/OBJ export workflows while adding on-demand Nimi AI (`scene_architect` slot) and passive cross-app `integration.provide` (`io.github.nimiplatform.3d-new-era-ai.scenes.v1`).

## Features

- **Interactive Three.js WebGL Viewport**: Smooth orbit/pan/zoom camera, studio grid & soft PCF shadows, 3-point lighting rig (ambient/hemisphere + key + rim + fill), raycasted click-to-select with selection bounds, wireframe/shaded toggle, auto-rotate turntable, Front/Iso/Top camera presets, and an interactive isometric SVG fallback preview when WebGL is unavailable.
- **Scene Graph & Parametric Inspector**: Full CRUD (add, select, visibility toggle, duplicate, delete) for 9 parametric geometries (`Box`, `Sphere`, `Cylinder`, `Cone`, `Torus`, `TorusKnot`, `Icosahedron`, `Extruded Arch`, `Stepped Pedestal`), numeric Transform controls (`position`, `rotation`, `scale`), PBR Material controls (`color`, `metalness`, `roughness`, `emissive`, `emissiveIntensity`, `opacity`, `wireframe`), and 4 Environment Lighting presets (`Studio Day`, `Neon Cyber`, `Sunset Warm`, `Clay Render`).
- **Starter Showcase Scenes & Portable Export**: Three multi-object showcase scenes (*Minimalist Architectural Pavilion*, *Floating Crystal Observatory*, *Cyberpunk Desk Diorama*) stored in `localStorage`, plus binary **GLB / GLTF** export (`GLTFExporter`), **Wavefront OBJ** export, and validated **JSON** scene backup/import.
- **On-Demand Nimi AI (`scene_architect` slot)**: Slide-over **AI 3D Scene Architect** drawer mounting `<nimi-model-pill slot-id="scene_architect" />`, featuring **Text → 3D Procedural Scene Generator** (with 1-click Replace/Append into the live viewport) and **Lighting & Material Art Director** (with 1-click Apply Palette).
- **Cross-App Integration (`integration.provide`)**: Passively registers `io.github.nimiplatform.3d-new-era-ai.scenes.v1` with `scenes.list_projects` and `scenes.get_summary` (`effect: 'read'`, `retryPolicy: 'none'`, `supportsCancel: false`).

## Development Scripts

```bash
pnpm install
pnpm run sync
pnpm run test
pnpm run build
pnpm run build:web
pnpm run check
pnpm run pack
```
