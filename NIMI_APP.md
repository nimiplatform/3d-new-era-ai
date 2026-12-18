# 3D New Era AI — Interactive 3D Scene & Parametric Model Studio

3D New Era AI is a local-first interactive 3D scene studio and parametric model builder powered by Three.js WebGL. Compose architectural pavilions, dioramas, and geometric sculptures offline with real-time 3-point lighting and shadows, inspect and fine-tune transforms and PBR materials, switch studio environments, and export your creations to industry-standard `.glb`/`.gltf`, `.obj`, or `.json` files.

## First Steps

1. **Orbit the live 3D studio immediately** — 3D New Era AI opens offline with three ready-to-explore showcase scenes (*Minimalist Architectural Pavilion*, *Floating Crystal Observatory*, and *Cyberpunk Desk Diorama*). Drag to orbit, right-drag to pan, scroll to zoom, or jump between **Iso**, **Front**, and **Top** camera presets. No sign-in is required.
2. **Build & edit parametric geometry** — Add Boxes, Spheres, Cylinders, Cones, Torus rings, Torus Knots, Icosahedrons, Extruded Arches, and Stepped Pedestals from the toolbar or Scene Graph. Click any object in the 3D viewport or Scene Graph to duplicate, hide, delete, or edit its **Position**, **Rotation**, **Scale**, and **PBR Material** (base color, metalness, roughness, emissive glow, opacity, and wireframe).
3. **Shape the atmosphere** — Switch between **Studio Day**, **Neon Cyber**, **Sunset Warm**, and **Clay Render** lighting presets, toggle global wireframe inspection or auto-rotate turntable mode, and create or duplicate projects in your local Scene Library.
4. **Export anywhere** — Click **Export GLB** (or **GLTF**), **Export OBJ**, or **JSON Backup / Import** to move your 3D models into Blender, Rhino, Unreal Engine, Unity, or another device.

## Optional AI 3D Scene Architect (Nimi Runtime)

Open the on-demand **AI Scene Architect** drawer from the top studio bar whenever you want generative assistance routed through your connected Nimi PC (`scene_architect` slot):

- **Text → 3D Procedural Scene Generator** — Describe an object, interior, or diorama in plain language (for example, *"A glowing Japanese torii gate with stone lanterns on a mossy island"*). The model outputs validated parametric 3D meshes, transforms, PBR materials, and lighting that you can load into the live viewport (replace or append) with one click.
- **Lighting & Material Art Director** — Analyze your active scene and generate a cohesive color palette, metalness/roughness finish profile, and 3-point lighting preset, then apply the palette directly to your scene with one click.

If Nimi is not connected or the `scene_architect` slot is not configured yet, triggering an AI generation opens Nimi Center to guide setup without clearing or altering your active 3D scene or local library.

## Cross-App 3D Scenes Integration

When connected to Nimi Runtime, 3D New Era AI passively registers the local partner service `io.github.nimiplatform.3d-new-era-ai.scenes.v1` (**3D New Era AI · 3D Scene Studio**) so permitted Nimi Apps can read your local scene library catalog (`scenes.list_projects`) and detailed scene geometry/material summaries (`scenes.get_summary`). Permissions are managed in Nimi Home, and the service unregisters automatically whenever your Nimi session disconnects or is revoked.

## Data & Privacy

- All 3D scene projects, parametric meshes, material settings, lighting presets, and theme preferences are stored locally in your browser's `localStorage` on this device.
- No 3D scenes, exports, or usage telemetry are uploaded to third-party servers by this App.
- Only the prompt or active scene summary you explicitly submit inside the **AI Scene Architect** drawer is sent to your configured Nimi Runtime model.

## Limitations

- This local-first Nimi App runs entirely in the browser via Three.js WebGL and does not bundle the upstream desktop Rust raytracer, MCP server, or cloud connector.
- AI scene generation builds procedural assemblies from the studio's nine parametric geometry primitives; complex organic sculpting or texture painting should be refined after exporting `.glb` or `.obj` to a dedicated 3D DCC tool.
- Exported `.glb`, `.gltf`, `.obj`, and `.json` files do not embed an AI provenance watermark; review AI-assisted scenes before publishing.

## Help & Upstream Project

- 3D New Era AI Nimi adaptation & issue tracker: https://github.com/nimiplatform/3d-new-era-ai/issues
- Upstream 3D New Era AI project (MIT OR Apache-2.0): https://github.com/3dneweraai/3d-new-era-ai
- Upstream 3D New Era AI website: https://3dneweraai.com
