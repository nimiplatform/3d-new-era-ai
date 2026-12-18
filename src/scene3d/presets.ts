import type {
  LightingPresetConfig,
  LightingPresetId,
  SceneObject,
  SceneProject,
} from './types';

export const LIGHTING_PRESETS: Record<LightingPresetId, LightingPresetConfig> = {
  'studio-day': {
    id: 'studio-day',
    label: 'Studio Day',
    description: 'Warm architectural drafting daylight with crisp soft shadows.',
    background: '#ece7dc',
    fogColor: '#ece7dc',
    fogNear: 18,
    fogFar: 46,
    ambientColor: '#ffffff',
    ambientIntensity: 0.9,
    groundColor: '#d9d2c4',
    gridPrimary: '#9d9586',
    gridSecondary: '#cfc8b9',
    keyColor: '#fff6e8',
    keyIntensity: 2.1,
    keyPosition: [7, 12, 8],
    rimColor: '#9ab7ff',
    rimIntensity: 0.95,
    rimPosition: [-8, 7, -7],
    fillColor: '#e8eefc',
    fillIntensity: 0.55,
    fillPosition: [-6, 4, 6],
  },
  'neon-cyber': {
    id: 'neon-cyber',
    label: 'Neon Cyber',
    description: 'Obsidian dark stage with electric cyan key and magenta rim.',
    background: '#0d0f18',
    fogColor: '#0d0f18',
    fogNear: 14,
    fogFar: 38,
    ambientColor: '#3a4678',
    ambientIntensity: 0.55,
    groundColor: '#131624',
    gridPrimary: '#304378',
    gridSecondary: '#1c233d',
    keyColor: '#66e3ff',
    keyIntensity: 2.0,
    keyPosition: [6, 10, 7],
    rimColor: '#ff4fd8',
    rimIntensity: 1.7,
    rimPosition: [-7, 6, -6],
    fillColor: '#7b61ff',
    fillIntensity: 0.75,
    fillPosition: [-5, 3, 6],
  },
  'sunset-warm': {
    id: 'sunset-warm',
    label: 'Sunset Warm',
    description: 'Golden-hour architectural sun with cool indigo dusk fill.',
    background: '#221a19',
    fogColor: '#221a19',
    fogNear: 16,
    fogFar: 42,
    ambientColor: '#a68172',
    ambientIntensity: 0.65,
    groundColor: '#2d2321',
    gridPrimary: '#6d544c',
    gridSecondary: '#3b2e2a',
    keyColor: '#ff9d5c',
    keyIntensity: 2.35,
    keyPosition: [10, 6.5, 6],
    rimColor: '#7d93ff',
    rimIntensity: 1.15,
    rimPosition: [-8, 8, -7],
    fillColor: '#ffd4a6',
    fillIntensity: 0.5,
    fillPosition: [-4, 4, 7],
  },
  'clay-render': {
    id: 'clay-render',
    label: 'Clay Render',
    description: 'Monochrome architectural maquette study highlighting form & silhouette.',
    background: '#e4e1da',
    fogColor: '#e4e1da',
    fogNear: 18,
    fogFar: 44,
    ambientColor: '#f7f5f0',
    ambientIntensity: 1.0,
    groundColor: '#d5d1c8',
    gridPrimary: '#8c8880',
    gridSecondary: '#c7c3ba',
    keyColor: '#ffffff',
    keyIntensity: 2.0,
    keyPosition: [6, 11, 7],
    rimColor: '#d4ddf5',
    rimIntensity: 0.85,
    rimPosition: [-7, 7, -6],
    fillColor: '#f3efe6',
    fillIntensity: 0.6,
    fillPosition: [-5, 4, 6],
    clayOverride: true,
  },
};

export function resolveEffectiveLighting(project: SceneProject): LightingPresetConfig {
  const base = LIGHTING_PRESETS[project.lightingPreset] ?? LIGHTING_PRESETS['studio-day'];
  if (!project.customLighting) {
    return base;
  }
  return {
    ...base,
    ...(project.customLighting.background
      ? {
          background: project.customLighting.background,
          fogColor: project.customLighting.background,
        }
      : {}),
    ...(project.customLighting.ambientColor
      ? { ambientColor: project.customLighting.ambientColor }
      : {}),
    ...(typeof project.customLighting.ambientIntensity === 'number'
      ? { ambientIntensity: project.customLighting.ambientIntensity }
      : {}),
    ...(project.customLighting.keyColor ? { keyColor: project.customLighting.keyColor } : {}),
    ...(typeof project.customLighting.keyIntensity === 'number'
      ? { keyIntensity: project.customLighting.keyIntensity }
      : {}),
    ...(project.customLighting.rimColor ? { rimColor: project.customLighting.rimColor } : {}),
    ...(typeof project.customLighting.rimIntensity === 'number'
      ? { rimIntensity: project.customLighting.rimIntensity }
      : {}),
    ...(project.customLighting.fillColor ? { fillColor: project.customLighting.fillColor } : {}),
    ...(typeof project.customLighting.fillIntensity === 'number'
      ? { fillIntensity: project.customLighting.fillIntensity }
      : {}),
  };
}

function makeObj(
  id: string,
  name: string,
  geometry: SceneObject['geometry'],
  position: [number, number, number],
  rotation: [number, number, number],
  scale: [number, number, number],
  material: Partial<SceneObject['material']> & { color: string },
): SceneObject {
  return {
    id,
    name,
    geometry,
    transform: { position, rotation, scale },
    material: {
      color: material.color,
      metalness: material.metalness ?? 0.12,
      roughness: material.roughness ?? 0.55,
      emissive: material.emissive ?? '#000000',
      emissiveIntensity: material.emissiveIntensity ?? 0,
      wireframe: material.wireframe ?? false,
      opacity: material.opacity ?? 1,
    },
    visible: true,
  };
}

export function createStarterProjects(nowIso = '2026-12-18T12:00:00.000Z'): SceneProject[] {
  const pavilion: SceneProject = {
    id: 'proj_pavilion',
    name: 'Minimalist Architectural Pavilion',
    description:
      'Travertine plinth, cantilevered cedar roof, vaulted arch portal, reflecting basin, and sculptural bronze torus centerpiece.',
    lightingPreset: 'studio-day',
    createdAt: nowIso,
    updatedAt: nowIso,
    objects: [
      makeObj('pav_plinth', 'Travertine Plinth', 'box', [0, 0.18, 0], [0, 0, 0], [6.6, 0.36, 5.2], {
        color: '#dfd8ca',
        roughness: 0.72,
        metalness: 0.04,
      }),
      makeObj('pav_pool', 'Reflecting Pool', 'box', [1.55, 0.37, 0.35], [0, 0, 0], [2.4, 0.06, 3.2], {
        color: '#2c5a68',
        roughness: 0.1,
        metalness: 0.72,
      }),
      makeObj('pav_roof', 'Cantilevered Cedar Roof', 'box', [-0.35, 3.18, -0.15], [0, 0, 0], [5.8, 0.24, 4.4], {
        color: '#8f6544',
        roughness: 0.62,
        metalness: 0.06,
      }),
      makeObj('pav_col_fl', 'Limestone Column NW', 'cylinder', [-2.55, 1.72, -1.75], [0, 0, 0], [0.42, 2.25, 0.42], {
        color: '#ede7db',
        roughness: 0.65,
      }),
      makeObj('pav_col_fr', 'Limestone Column SW', 'cylinder', [-2.55, 1.72, 1.45], [0, 0, 0], [0.42, 2.25, 0.42], {
        color: '#ede7db',
        roughness: 0.65,
      }),
      makeObj('pav_col_bl', 'Limestone Column NE', 'cylinder', [1.45, 1.72, -1.75], [0, 0, 0], [0.42, 2.25, 0.42], {
        color: '#ede7db',
        roughness: 0.65,
      }),
      makeObj('pav_arch', 'Vaulted Entrance Arch', 'arch', [-0.7, 1.62, -1.6], [0, 0, 0], [2.15, 1.75, 1.35], {
        color: '#e6dfd0',
        roughness: 0.66,
      }),
      makeObj('pav_pedestal', 'Sculpture Plinth', 'pedestal', [-0.65, 0.86, 0.25], [0, 0, 0], [0.95, 1.0, 0.95], {
        color: '#cfc7b7',
        roughness: 0.58,
      }),
      makeObj('pav_torus', 'Bronze Torus Sculpture', 'torus', [-0.65, 1.98, 0.25], [14, 28, 0], [0.92, 0.92, 0.92], {
        color: '#b57f42',
        metalness: 0.88,
        roughness: 0.22,
      }),
      makeObj('pav_light_bar', 'Recessed Ceiling Light', 'box', [-0.65, 3.04, 0.25], [0, 0, 0], [2.8, 0.05, 0.18], {
        color: '#fff8e8',
        emissive: '#ffdfaa',
        emissiveIntensity: 1.5,
        roughness: 0.2,
      }),
      makeObj('pav_bench', 'Teak Gallery Bench', 'box', [-1.85, 0.62, 0.3], [0, 90, 0], [1.6, 0.14, 0.48], {
        color: '#7b5336',
        roughness: 0.56,
      }),
      makeObj('pav_cypress', 'Courtyard Cypress', 'cone', [2.45, 1.46, -1.55], [0, 0, 0], [0.78, 1.85, 0.78], {
        color: '#3f6b4f',
        roughness: 0.78,
      }),
    ],
  };

  const observatory: SceneProject = {
    id: 'proj_observatory',
    name: 'Floating Crystal Observatory',
    description:
      'Stepped basalt pedestal beneath a levitating emissive crystal core framed by orbital brass astrolabe rings.',
    lightingPreset: 'sunset-warm',
    createdAt: nowIso,
    updatedAt: nowIso,
    objects: [
      makeObj('obs_base', 'Basalt Sanctuary Pedestal', 'pedestal', [0, 0.75, 0], [0, 0, 0], [2.4, 1.5, 2.4], {
        color: '#343138',
        metalness: 0.28,
        roughness: 0.62,
      }),
      makeObj('obs_core', 'Levitating Aether Crystal', 'icosahedron', [0, 2.75, 0], [18, 35, 12], [1.3, 1.75, 1.3], {
        color: '#6ce5ff',
        metalness: 0.18,
        roughness: 0.12,
        emissive: '#2fb8ff',
        emissiveIntensity: 1.35,
        opacity: 0.94,
      }),
      makeObj('obs_ring_outer', 'Astrolabe Outer Ring', 'torus', [0, 2.75, 0], [58, 18, 0], [2.65, 2.65, 0.65], {
        color: '#d9a452',
        metalness: 0.88,
        roughness: 0.24,
      }),
      makeObj('obs_ring_inner', 'Astrolabe Meridian Ring', 'torus', [0, 2.75, 0], [-36, 48, 22], [1.95, 1.95, 0.55], {
        color: '#e5be78',
        metalness: 0.9,
        roughness: 0.2,
      }),
      makeObj('obs_arch_n', 'North Celestial Arch', 'arch', [0, 1.48, -2.55], [0, 0, 0], [1.75, 2.05, 0.95], {
        color: '#4c4652',
        metalness: 0.25,
        roughness: 0.58,
      }),
      makeObj('obs_shard_1', 'Crystal Shard Alpha', 'cone', [2.05, 3.15, 0.85], [15, 0, -25], [0.42, 0.85, 0.42], {
        color: '#ff9666',
        emissive: '#ff6e40',
        emissiveIntensity: 0.95,
        roughness: 0.2,
      }),
      makeObj('obs_shard_2', 'Crystal Shard Beta', 'cone', [-2.1, 2.55, -0.75], [-18, 0, 24], [0.38, 0.78, 0.38], {
        color: '#8aa0ff',
        emissive: '#5974ff',
        emissiveIntensity: 1.0,
        roughness: 0.2,
      }),
      makeObj('obs_shard_3', 'Crystal Shard Gamma', 'icosahedron', [1.45, 4.15, -1.2], [25, 40, 0], [0.45, 0.45, 0.45], {
        color: '#ffd089',
        emissive: '#ffb04f',
        emissiveIntensity: 0.9,
        roughness: 0.22,
      }),
      makeObj('obs_scope', 'Brass Refractor Tube', 'cylinder', [-1.85, 1.15, 1.75], [52, -32, 0], [0.44, 1.45, 0.44], {
        color: '#c79348',
        metalness: 0.85,
        roughness: 0.28,
      }),
      makeObj('obs_beacon', 'Zenith Beacon Orb', 'sphere', [0, 4.75, 0], [0, 0, 0], [0.42, 0.42, 0.42], {
        color: '#fff1cc',
        emissive: '#ffcf70',
        emissiveIntensity: 1.8,
        roughness: 0.15,
      }),
    ],
  };

  const cyberDesk: SceneProject = {
    id: 'proj_cyber_desk',
    name: 'Cyberpunk Desk Diorama',
    description:
      'Dark carbon studio workstation with an ultrawide emissive display, neon halo lamp, acoustic towers, and a floating holographic knot.',
    lightingPreset: 'neon-cyber',
    createdAt: nowIso,
    updatedAt: nowIso,
    objects: [
      makeObj('desk_top', 'Carbon Workstation Top', 'box', [0, 1.42, 0], [0, 0, 0], [5.4, 0.16, 2.5], {
        color: '#1f2330',
        metalness: 0.45,
        roughness: 0.38,
      }),
      makeObj('desk_leg_l', 'Steel Frame Leg L', 'box', [-2.35, 0.68, 0], [0, 0, 0], [0.18, 1.36, 2.1], {
        color: '#171923',
        metalness: 0.72,
        roughness: 0.35,
      }),
      makeObj('desk_leg_r', 'Steel Frame Leg R', 'box', [2.35, 0.68, 0], [0, 0, 0], [0.18, 1.36, 2.1], {
        color: '#171923',
        metalness: 0.72,
        roughness: 0.35,
      }),
      makeObj('desk_monitor_frame', 'Ultrawide Monitor Bezel', 'box', [-0.25, 2.42, -0.68], [0, 0, 0], [2.95, 1.18, 0.12], {
        color: '#151821',
        metalness: 0.6,
        roughness: 0.3,
      }),
      makeObj('desk_monitor_screen', 'Ultrawide OLED Canvas', 'box', [-0.25, 2.42, -0.6], [0, 0, 0], [2.78, 1.02, 0.04], {
        color: '#17384d',
        emissive: '#1fd6ff',
        emissiveIntensity: 1.25,
        roughness: 0.14,
        metalness: 0.2,
      }),
      makeObj('desk_monitor_stand', 'Monitor Neck Stand', 'cylinder', [-0.25, 1.72, -0.7], [0, 0, 0], [0.22, 0.45, 0.22], {
        color: '#2a3040',
        metalness: 0.8,
        roughness: 0.26,
      }),
      makeObj('desk_keyboard', 'Mechanical Deck', 'box', [-0.35, 1.54, 0.35], [4, 0, 0], [1.45, 0.08, 0.52], {
        color: '#262b3b',
        emissive: '#ff44c8',
        emissiveIntensity: 0.45,
        roughness: 0.4,
      }),
      makeObj('desk_holo_pad', 'Hologram Emitter Pad', 'pedestal', [1.68, 1.68, 0.12], [0, 0, 0], [0.78, 0.36, 0.78], {
        color: '#222838',
        metalness: 0.78,
        roughness: 0.25,
      }),
      makeObj('desk_holo_knot', 'Holographic Torus Knot', 'torusKnot', [1.68, 2.48, 0.12], [15, 32, 0], [0.78, 0.78, 0.78], {
        color: '#ff66de',
        emissive: '#ff36c6',
        emissiveIntensity: 1.45,
        metalness: 0.3,
        roughness: 0.18,
        wireframe: true,
      }),
      makeObj('desk_lamp_halo', 'Neon Desk Halo Lamp', 'torus', [-2.05, 2.38, -0.35], [0, 26, 0], [0.72, 0.72, 0.5], {
        color: '#7ef3ff',
        emissive: '#3ae8ff',
        emissiveIntensity: 1.65,
        roughness: 0.15,
      }),
      makeObj('desk_speaker', 'Studio Monitor Speaker', 'box', [-2.05, 1.88, -0.58], [0, 18, 0], [0.46, 0.76, 0.48], {
        color: '#1e2230',
        metalness: 0.35,
        roughness: 0.45,
      }),
      makeObj('desk_mug', 'Ceramic Studio Mug', 'cylinder', [0.82, 1.66, 0.42], [0, 0, 0], [0.24, 0.26, 0.24], {
        color: '#f2ece1',
        roughness: 0.32,
      }),
    ],
  };

  return [pavilion, observatory, cyberDesk];
}
