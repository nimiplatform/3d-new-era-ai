import { describe, expect, it } from 'vitest';
import {
  exportSceneToGltf,
  exportSceneToObj,
  parseSceneBackupJson,
  serializeSceneProject,
} from '../exporters';
import {
  buildThreeGeometry,
  computeSceneBounds,
  createDefaultObject,
  duplicateSceneObject,
  estimateSceneTriangles,
  normalizeSceneObject,
  resolveGeometryKind,
  sanitizeHexColor,
} from '../geometry';
import { createStarterProjects } from '../presets';
import { GEOMETRY_KINDS } from '../types';

describe('3D scene geometry math and exporters', () => {
  it('constructs valid Three.js BufferGeometry with vertices and normals for all 9 parametric kinds', () => {
    for (const kind of GEOMETRY_KINDS) {
      const geom = buildThreeGeometry(kind);
      const pos = geom.getAttribute('position');
      expect(pos).toBeDefined();
      expect(pos.count).toBeGreaterThan(10);
      expect(geom.getAttribute('normal')).toBeDefined();
      geom.dispose();
    }
  });

  it('computes accurate axis-aligned scene bounds and skips hidden objects', () => {
    const boxA = createDefaultObject('box', 0);
    boxA.transform.position = [0, 0.5, 0];
    boxA.transform.scale = [2, 1, 2]; // X: [-1, 1], Y: [0, 1], Z: [-1, 1]

    const boxB = createDefaultObject('box', 1);
    boxB.transform.position = [4, 2, 0];
    boxB.transform.scale = [2, 2, 2]; // X: [3, 5], Y: [1, 3], Z: [-1, 1]

    const hiddenFar = createDefaultObject('box', 2);
    hiddenFar.transform.position = [30, 30, 30];
    hiddenFar.visible = false;

    const bounds = computeSceneBounds([boxA, boxB, hiddenFar]);
    expect(bounds.min).toEqual([-1, 0, -1]);
    expect(bounds.max).toEqual([5, 3, 1]);
    expect(bounds.size).toEqual([6, 3, 2]);
    expect(bounds.center).toEqual([2, 1.5, 0]);
    expect(bounds.radius).toBeGreaterThan(3);
  });

  it('clamps extreme transforms/materials and resolves natural geometry aliases', () => {
    expect(resolveGeometryKind('torii')).toBe('arch');
    expect(resolveGeometryKind('crystal')).toBe('icosahedron');
    expect(resolveGeometryKind('plinth')).toBe('pedestal');
    expect(resolveGeometryKind('pillar')).toBe('cylinder');
    expect(sanitizeHexColor('abc')).toBe('#aabbcc');
    expect(sanitizeHexColor('not-a-color', '#112233')).toBe('#112233');

    const normalized = normalizeSceneObject(
      {
        name: 'Extreme Mesh',
        geometry: 'gate',
        position: [999, -500, 1.5],
        rotation: [720, -450, 15],
        scale: [0.001, 200, -5],
        color: 'ff00aa',
        metalness: 9,
        roughness: -3,
        emissiveIntensity: 99,
        opacity: 0,
      },
      0,
    );

    expect(normalized.geometry).toBe('arch');
    expect(normalized.transform.position).toEqual([40, -40, 1.5]);
    expect(normalized.transform.rotation).toEqual([360, -360, 15]);
    expect(normalized.transform.scale).toEqual([0.05, 25, 0.05]);
    expect(normalized.material.color).toBe('#ff00aa');
    expect(normalized.material.metalness).toBe(1);
    expect(normalized.material.roughness).toBe(0.04);
    expect(normalized.material.emissiveIntensity).toBe(4);
    expect(normalized.material.opacity).toBe(0.15);
  });

  it('duplicates a scene object with a fresh id and deterministic offset', () => {
    const src = createDefaultObject('pedestal', 0);
    const copy = duplicateSceneObject(src);

    expect(copy.id).not.toBe(src.id);
    expect(copy.name).toBe(`${src.name} Copy`);
    expect(copy.transform.position[0]).toBeGreaterThan(src.transform.position[0]);
    expect(copy.transform.position[1]).toBe(src.transform.position[1]);
  });

  it('exports valid world-transformed Wavefront OBJ with object groups, vertices, normals, and faces', () => {
    const [pavilion] = createStarterProjects();
    const smallScene = {
      ...pavilion!,
      objects: pavilion!.objects.slice(0, 3),
    };

    const objText = exportSceneToObj(smallScene);
    expect(objText).toContain('# 3D New Era AI — Wavefront OBJ Export');
    expect(objText).toContain('o Travertine_Plinth');
    expect(objText).toContain('o Reflecting_Pool');
    expect(objText).toContain('o Cantilevered_Cedar_Roof');

    const vLines = objText.split('\n').filter((l) => l.startsWith('v '));
    const vnLines = objText.split('\n').filter((l) => l.startsWith('vn '));
    const fLines = objText.split('\n').filter((l) => l.startsWith('f '));
    expect(vLines.length).toBeGreaterThanOrEqual(72); // 3 boxes * 24 vertices
    expect(vnLines.length).toBe(vLines.length);
    expect(fLines.length).toBeGreaterThanOrEqual(36); // 3 boxes * 12 triangles
    expect(estimateSceneTriangles(smallScene.objects)).toBe(36);
  });

  it('exports valid GLTF JSON via Three.js GLTFExporter', async () => {
    const [pavilion] = createStarterProjects();
    const miniScene = {
      ...pavilion!,
      objects: pavilion!.objects.slice(0, 2),
    };

    const gltfString = await exportSceneToGltf(miniScene, { binary: false });
    expect(typeof gltfString).toBe('string');
    const parsed = JSON.parse(gltfString as string) as {
      asset?: { version?: string };
      meshes?: unknown[];
      materials?: unknown[];
    };
    expect(parsed.asset?.version).toBe('2.0');
    expect(parsed.meshes?.length).toBe(2);
    expect(parsed.materials?.length).toBeGreaterThanOrEqual(1);
  });

  it('round-trips JSON scene backups and rejects malformed JSON safely', () => {
    const starters = createStarterProjects();
    expect(starters).toHaveLength(3);

    const serialized = serializeSceneProject(starters[1]!);
    const restored = parseSceneBackupJson(serialized);
    expect(restored).not.toBeNull();
    expect(restored?.name).toBe('Floating Crystal Observatory');
    expect(restored?.lightingPreset).toBe('sunset-warm');
    expect(restored?.objects.length).toBe(starters[1]!.objects.length);

    expect(parseSceneBackupJson('not json {')).toBeNull();
    expect(parseSceneBackupJson(JSON.stringify({ hello: 'world' }))).toBeNull();
  });
});
