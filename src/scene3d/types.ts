export type Vec3 = [number, number, number];

export const GEOMETRY_KINDS = [
  'box',
  'sphere',
  'cylinder',
  'cone',
  'torus',
  'torusKnot',
  'icosahedron',
  'arch',
  'pedestal',
] as const;

export type GeometryKind = (typeof GEOMETRY_KINDS)[number];

export const GEOMETRY_LABELS: Record<GeometryKind, string> = {
  box: 'Box',
  sphere: 'Sphere',
  cylinder: 'Cylinder',
  cone: 'Cone',
  torus: 'Torus',
  torusKnot: 'Torus Knot',
  icosahedron: 'Icosahedron',
  arch: 'Extruded Arch',
  pedestal: 'Pedestal',
};

export const LIGHTING_PRESET_IDS = [
  'studio-day',
  'neon-cyber',
  'sunset-warm',
  'clay-render',
] as const;

export type LightingPresetId = (typeof LIGHTING_PRESET_IDS)[number];

export type CameraPresetId = 'iso' | 'front' | 'top';

export type ThemePreference = 'auto' | 'light' | 'dark';

export interface MaterialSpec {
  color: string;
  metalness: number;
  roughness: number;
  emissive: string;
  emissiveIntensity: number;
  wireframe: boolean;
  opacity: number;
}

export interface TransformSpec {
  position: Vec3;
  rotation: Vec3; // Degrees [rx, ry, rz]
  scale: Vec3;
}

export interface SceneObject {
  id: string;
  name: string;
  geometry: GeometryKind;
  transform: TransformSpec;
  material: MaterialSpec;
  visible: boolean;
}

export interface LightingPresetConfig {
  id: LightingPresetId;
  label: string;
  description: string;
  background: string;
  fogColor: string;
  fogNear: number;
  fogFar: number;
  ambientColor: string;
  ambientIntensity: number;
  groundColor: string;
  gridPrimary: string;
  gridSecondary: string;
  keyColor: string;
  keyIntensity: number;
  keyPosition: Vec3;
  rimColor: string;
  rimIntensity: number;
  rimPosition: Vec3;
  fillColor: string;
  fillIntensity: number;
  fillPosition: Vec3;
  clayOverride?: boolean;
}

export interface LightingTweaks {
  background?: string;
  ambientColor?: string;
  ambientIntensity?: number;
  keyColor?: string;
  keyIntensity?: number;
  rimColor?: string;
  rimIntensity?: number;
  fillColor?: string;
  fillIntensity?: number;
}

export interface SceneProject {
  id: string;
  name: string;
  description: string;
  lightingPreset: LightingPresetId;
  customLighting?: LightingTweaks;
  objects: SceneObject[];
  createdAt: string;
  updatedAt: string;
}

export interface StudioState {
  version: 1;
  activeProjectId: string;
  projects: SceneProject[];
  theme: ThemePreference;
}

export interface SceneBounds {
  min: Vec3;
  max: Vec3;
  center: Vec3;
  size: Vec3;
  radius: number;
}

let idCounter = 0;

export function createId(prefix = 'obj'): string {
  idCounter += 1;
  const random = Math.random().toString(36).slice(2, 7);
  return `${prefix}_${Date.now().toString(36)}_${idCounter.toString(36)}_${random}`;
}
