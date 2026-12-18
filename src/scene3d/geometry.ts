import * as THREE from 'three';
import {
  createId,
  GEOMETRY_KINDS,
  GEOMETRY_LABELS,
  type GeometryKind,
  type MaterialSpec,
  type SceneBounds,
  type SceneObject,
  type TransformSpec,
  type Vec3,
} from './types';

export function clampNumber(value: number, min: number, max: number): number {
  if (!Number.isFinite(value)) return min;
  return Math.max(min, Math.min(max, value));
}

export function roundNumber(value: number, decimals = 3): number {
  if (!Number.isFinite(value)) return 0;
  const factor = 10 ** decimals;
  return Math.round(value * factor) / factor;
}

export function degToRad(deg: number): number {
  return (deg * Math.PI) / 180;
}

export function radToDeg(rad: number): number {
  return (rad * 180) / Math.PI;
}

export function sanitizeHexColor(value: unknown, fallback = '#d8d2c5'): string {
  if (typeof value !== 'string') return fallback;
  const trimmed = value.trim();
  const sixDigit = trimmed.match(/^#?([0-9a-fA-F]{6})$/);
  if (sixDigit?.[1]) {
    return `#${sixDigit[1].toLowerCase()}`;
  }
  const threeDigit = trimmed.match(/^#?([0-9a-fA-F]{3})$/);
  if (threeDigit?.[1]) {
    const [r, g, b] = threeDigit[1].split('');
    return `#${r}${r}${g}${g}${b}${b}`.toLowerCase();
  }
  return fallback;
}

export function sanitizeVec3(
  value: unknown,
  fallback: Vec3,
  min: number,
  max: number,
): Vec3 {
  if (Array.isArray(value) && value.length >= 3) {
    const x = typeof value[0] === 'number' ? value[0] : Number(value[0]);
    const y = typeof value[1] === 'number' ? value[1] : Number(value[1]);
    const z = typeof value[2] === 'number' ? value[2] : Number(value[2]);
    return [
      roundNumber(clampNumber(Number.isFinite(x) ? x : fallback[0], min, max)),
      roundNumber(clampNumber(Number.isFinite(y) ? y : fallback[1], min, max)),
      roundNumber(clampNumber(Number.isFinite(z) ? z : fallback[2], min, max)),
    ];
  }
  if (value && typeof value === 'object') {
    const rec = value as Record<string, unknown>;
    const x = typeof rec.x === 'number' ? rec.x : Number(rec.x);
    const y = typeof rec.y === 'number' ? rec.y : Number(rec.y);
    const z = typeof rec.z === 'number' ? rec.z : Number(rec.z);
    if (Number.isFinite(x) || Number.isFinite(y) || Number.isFinite(z)) {
      return [
        roundNumber(clampNumber(Number.isFinite(x) ? x : fallback[0], min, max)),
        roundNumber(clampNumber(Number.isFinite(y) ? y : fallback[1], min, max)),
        roundNumber(clampNumber(Number.isFinite(z) ? z : fallback[2], min, max)),
      ];
    }
  }
  return [...fallback] as Vec3;
}

const GEOMETRY_ALIASES: Record<string, GeometryKind> = {
  box: 'box',
  cube: 'box',
  slab: 'box',
  beam: 'box',
  wall: 'box',
  plank: 'box',
  block: 'box',
  cuboid: 'box',
  sphere: 'sphere',
  orb: 'sphere',
  ball: 'sphere',
  globe: 'sphere',
  dome: 'sphere',
  cylinder: 'cylinder',
  pillar: 'cylinder',
  column: 'cylinder',
  post: 'cylinder',
  tube: 'cylinder',
  rod: 'cylinder',
  cone: 'cone',
  pyramid: 'cone',
  spire: 'cone',
  roof: 'cone',
  tree: 'cone',
  torus: 'torus',
  ring: 'torus',
  halo: 'torus',
  donut: 'torus',
  torusknot: 'torusKnot',
  torus_knot: 'torusKnot',
  'torus-knot': 'torusKnot',
  knot: 'torusKnot',
  sculpture: 'torusKnot',
  icosahedron: 'icosahedron',
  crystal: 'icosahedron',
  gem: 'icosahedron',
  polyhedron: 'icosahedron',
  rock: 'icosahedron',
  arch: 'arch',
  extrudedarch: 'arch',
  extruded_arch: 'arch',
  'extruded-arch': 'arch',
  portal: 'arch',
  gate: 'arch',
  torii: 'arch',
  doorway: 'arch',
  pedestal: 'pedestal',
  plinth: 'pedestal',
  stand: 'pedestal',
  podium: 'pedestal',
  altar: 'pedestal',
  lanternbase: 'pedestal',
};

export function resolveGeometryKind(raw: unknown): GeometryKind {
  if (typeof raw !== 'string') return 'box';
  const normalized = raw.trim().toLowerCase().replace(/\s+/g, '');
  if ((GEOMETRY_KINDS as readonly string[]).includes(raw.trim())) {
    return raw.trim() as GeometryKind;
  }
  return GEOMETRY_ALIASES[normalized] ?? 'box';
}

/**
 * Natural unscaled half-height for each parametric primitive so objects sit flush on Y=0.
 */
export const GEOMETRY_HALF_EXTENTS: Record<GeometryKind, Vec3> = {
  box: [0.5, 0.5, 0.5],
  sphere: [0.55, 0.55, 0.55],
  cylinder: [0.45, 0.6, 0.45],
  cone: [0.55, 0.6, 0.55],
  torus: [0.69, 0.69, 0.17],
  torusKnot: [0.68, 0.68, 0.35],
  icosahedron: [0.58, 0.58, 0.58],
  arch: [0.62, 0.72, 0.2],
  pedestal: [0.56, 0.5, 0.56],
};

function buildExtrudedArchGeometry(): THREE.BufferGeometry {
  const outerW = 0.6;
  const outerH = 1.4;
  const innerR = 0.34;
  const springY = 0.78;

  const shape = new THREE.Shape();
  shape.moveTo(-outerW, 0);
  shape.lineTo(-innerR, 0);
  shape.lineTo(-innerR, springY);
  shape.absarc(0, springY, innerR, Math.PI, 0, true);
  shape.lineTo(innerR, 0);
  shape.lineTo(outerW, 0);
  shape.lineTo(outerW, outerH);
  shape.lineTo(-outerW, outerH);
  shape.closePath();

  const extrude = new THREE.ExtrudeGeometry(shape, {
    depth: 0.34,
    bevelEnabled: true,
    bevelThickness: 0.03,
    bevelSize: 0.025,
    bevelSegments: 2,
    curveSegments: 20,
  });
  extrude.center();
  extrude.computeVertexNormals();
  return extrude;
}

function buildSteppedPedestalGeometry(): THREE.BufferGeometry {
  const profile: THREE.Vector2[] = [
    new THREE.Vector2(0.001, -0.5),
    new THREE.Vector2(0.56, -0.5),
    new THREE.Vector2(0.56, -0.38),
    new THREE.Vector2(0.46, -0.34),
    new THREE.Vector2(0.42, -0.28),
    new THREE.Vector2(0.36, -0.26),
    new THREE.Vector2(0.34, 0.24),
    new THREE.Vector2(0.42, 0.3),
    new THREE.Vector2(0.52, 0.38),
    new THREE.Vector2(0.52, 0.5),
    new THREE.Vector2(0.001, 0.5),
  ];
  const lathe = new THREE.LatheGeometry(profile, 24);
  lathe.computeVertexNormals();
  return lathe;
}

export function buildThreeGeometry(kind: GeometryKind): THREE.BufferGeometry {
  switch (kind) {
    case 'box':
      return new THREE.BoxGeometry(1, 1, 1);
    case 'sphere':
      return new THREE.SphereGeometry(0.55, 28, 20);
    case 'cylinder':
      return new THREE.CylinderGeometry(0.45, 0.45, 1.2, 24);
    case 'cone':
      return new THREE.ConeGeometry(0.55, 1.2, 24);
    case 'torus':
      return new THREE.TorusGeometry(0.52, 0.17, 18, 40);
    case 'torusKnot':
      return new THREE.TorusKnotGeometry(0.42, 0.13, 84, 16);
    case 'icosahedron':
      return new THREE.IcosahedronGeometry(0.58, 0);
    case 'arch':
      return buildExtrudedArchGeometry();
    case 'pedestal':
      return buildSteppedPedestalGeometry();
    default:
      return new THREE.BoxGeometry(1, 1, 1);
  }
}

const TRIANGLE_ESTIMATES: Record<GeometryKind, number> = {
  box: 12,
  sphere: 1064,
  cylinder: 96,
  cone: 48,
  torus: 1440,
  torusKnot: 2688,
  icosahedron: 20,
  arch: 340,
  pedestal: 480,
};

export function estimateObjectTriangles(kind: GeometryKind): number {
  return TRIANGLE_ESTIMATES[kind] ?? 12;
}

export function estimateSceneTriangles(objects: readonly SceneObject[]): number {
  let total = 0;
  for (const obj of objects) {
    if (obj.visible) {
      total += estimateObjectTriangles(obj.geometry);
    }
  }
  return total;
}

export function computeSceneBounds(objects: readonly SceneObject[]): SceneBounds {
  const visible = objects.filter((obj) => obj.visible);
  if (visible.length === 0) {
    return {
      min: [0, 0, 0],
      max: [0, 0, 0],
      center: [0, 0, 0],
      size: [0, 0, 0],
      radius: 1,
    };
  }

  let minX = Number.POSITIVE_INFINITY;
  let minY = Number.POSITIVE_INFINITY;
  let minZ = Number.POSITIVE_INFINITY;
  let maxX = Number.NEGATIVE_INFINITY;
  let maxY = Number.NEGATIVE_INFINITY;
  let maxZ = Number.NEGATIVE_INFINITY;

  for (const obj of visible) {
    const base = GEOMETRY_HALF_EXTENTS[obj.geometry] ?? [0.5, 0.5, 0.5];
    const [px, py, pz] = obj.transform.position;
    const [sx, sy, sz] = obj.transform.scale;
    // Conservative half-extent accounting for scale
    const hx = Math.abs(base[0] * sx);
    const hy = Math.abs(base[1] * sy);
    const hz = Math.abs(base[2] * sz);

    minX = Math.min(minX, px - hx);
    minY = Math.min(minY, py - hy);
    minZ = Math.min(minZ, pz - hz);
    maxX = Math.max(maxX, px + hx);
    maxY = Math.max(maxY, py + hy);
    maxZ = Math.max(maxZ, pz + hz);
  }

  const sizeX = Math.max(0, maxX - minX);
  const sizeY = Math.max(0, maxY - minY);
  const sizeZ = Math.max(0, maxZ - minZ);
  const centerX = (minX + maxX) / 2;
  const centerY = (minY + maxY) / 2;
  const centerZ = (minZ + maxZ) / 2;
  const radius = Math.max(0.5, Math.hypot(sizeX, sizeY, sizeZ) / 2);

  return {
    min: [roundNumber(minX), roundNumber(minY), roundNumber(minZ)],
    max: [roundNumber(maxX), roundNumber(maxY), roundNumber(maxZ)],
    center: [roundNumber(centerX), roundNumber(centerY), roundNumber(centerZ)],
    size: [roundNumber(sizeX), roundNumber(sizeY), roundNumber(sizeZ)],
    radius: roundNumber(radius),
  };
}

export function normalizeSceneObject(
  raw: Record<string, unknown>,
  index: number,
): SceneObject {
  const geometry = resolveGeometryKind(raw.geometry ?? raw.type ?? raw.kind ?? 'box');
  const rawTransform =
    raw.transform && typeof raw.transform === 'object'
      ? (raw.transform as Record<string, unknown>)
      : raw;
  const rawMaterial =
    raw.material && typeof raw.material === 'object'
      ? (raw.material as Record<string, unknown>)
      : raw;

  const halfHeight = GEOMETRY_HALF_EXTENTS[geometry][1];
  const scale = sanitizeVec3(rawTransform.scale, [1, 1, 1], 0.05, 25);
  const position = sanitizeVec3(
    rawTransform.position,
    [0, roundNumber(halfHeight * scale[1]), 0],
    -40,
    40,
  );
  const rotation = sanitizeVec3(rawTransform.rotation, [0, 0, 0], -360, 360);

  const transform: TransformSpec = { position, rotation, scale };
  const material: MaterialSpec = {
    color: sanitizeHexColor(rawMaterial.color, '#c8bfa9'),
    metalness: roundNumber(
      clampNumber(
        typeof rawMaterial.metalness === 'number'
          ? rawMaterial.metalness
          : Number(rawMaterial.metalness ?? 0.15),
        0,
        1,
      ),
      2,
    ),
    roughness: roundNumber(
      clampNumber(
        typeof rawMaterial.roughness === 'number'
          ? rawMaterial.roughness
          : Number(rawMaterial.roughness ?? 0.55),
        0.04,
        1,
      ),
      2,
    ),
    emissive: sanitizeHexColor(rawMaterial.emissive, '#000000'),
    emissiveIntensity: roundNumber(
      clampNumber(
        typeof rawMaterial.emissiveIntensity === 'number'
          ? rawMaterial.emissiveIntensity
          : Number(rawMaterial.emissiveIntensity ?? 0),
        0,
        4,
      ),
      2,
    ),
    wireframe: Boolean(rawMaterial.wireframe),
    opacity: roundNumber(
      clampNumber(
        typeof rawMaterial.opacity === 'number'
          ? rawMaterial.opacity
          : Number(rawMaterial.opacity ?? 1),
        0.15,
        1,
      ),
      2,
    ),
  };

  const nameRaw = typeof raw.name === 'string' ? raw.name.trim() : '';
  const idRaw = typeof raw.id === 'string' && raw.id.trim() ? raw.id.trim() : createId('mesh');

  return {
    id: idRaw,
    name: nameRaw || `${GEOMETRY_LABELS[geometry]} ${index + 1}`,
    geometry,
    transform,
    material,
    visible: raw.visible === undefined ? true : Boolean(raw.visible),
  };
}

const DEFAULT_ADD_PALETTE = [
  '#3b63e0',
  '#c9975b',
  '#4ca186',
  '#d46b5c',
  '#8b79d9',
  '#d8cbb8',
];

export function createDefaultObject(
  kind: GeometryKind,
  existingCount: number,
): SceneObject {
  const half = GEOMETRY_HALF_EXTENTS[kind];
  // Slight deterministic spiral offset so successive additions don't overlap invisibly
  const angle = existingCount * 0.95;
  const dist = existingCount === 0 ? 0 : Math.min(2.6, 0.8 + (existingCount % 4) * 0.55);
  const px = roundNumber(Math.cos(angle) * dist, 2);
  const pz = roundNumber(Math.sin(angle) * dist, 2);
  const py = roundNumber(half[1], 2);
  const color = DEFAULT_ADD_PALETTE[existingCount % DEFAULT_ADD_PALETTE.length]!;

  return {
    id: createId(kind),
    name: `${GEOMETRY_LABELS[kind]} ${existingCount + 1}`,
    geometry: kind,
    transform: {
      position: [px, py, pz],
      rotation: [0, 0, 0],
      scale: [1, 1, 1],
    },
    material: {
      color,
      metalness: kind === 'torus' || kind === 'torusKnot' ? 0.55 : 0.15,
      roughness: kind === 'sphere' || kind === 'icosahedron' ? 0.28 : 0.52,
      emissive: '#000000',
      emissiveIntensity: 0,
      wireframe: false,
      opacity: 1,
    },
    visible: true,
  };
}

export function duplicateSceneObject(source: SceneObject): SceneObject {
  return {
    ...source,
    id: createId(source.geometry),
    name: `${source.name} Copy`,
    transform: {
      position: [
        roundNumber(clampNumber(source.transform.position[0] + 0.85, -40, 40), 2),
        source.transform.position[1],
        roundNumber(clampNumber(source.transform.position[2] + 0.55, -40, 40), 2),
      ],
      rotation: [...source.transform.rotation] as Vec3,
      scale: [...source.transform.scale] as Vec3,
    },
    material: { ...source.material },
  };
}
