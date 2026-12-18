import * as THREE from 'three';
import { GLTFExporter } from 'three/examples/jsm/exporters/GLTFExporter.js';
import {
  buildThreeGeometry,
  clampNumber,
  degToRad,
  normalizeSceneObject,
  sanitizeHexColor,
} from './geometry';
import {
  createId,
  LIGHTING_PRESET_IDS,
  type LightingPresetId,
  type SceneObject,
  type SceneProject,
} from './types';

function sanitizeObjGroupName(name: string, index: number): string {
  const cleaned = name.replace(/[^a-zA-Z0-9_-]+/g, '_').replace(/^_+|_+$/g, '');
  return cleaned || `Mesh_${index + 1}`;
}

export function buildMeshFromSceneObject(
  obj: SceneObject,
  options: { readonly clayOverride?: boolean; readonly globalWireframe?: boolean } = {},
): THREE.Mesh {
  const geometry = buildThreeGeometry(obj.geometry);
  const useClay = Boolean(options.clayOverride);
  const material = new THREE.MeshStandardMaterial({
    color: new THREE.Color(useClay ? '#dedad1' : obj.material.color),
    metalness: useClay ? 0.04 : obj.material.metalness,
    roughness: useClay ? 0.78 : obj.material.roughness,
    emissive: new THREE.Color(useClay ? '#000000' : obj.material.emissive),
    emissiveIntensity: useClay ? 0 : obj.material.emissiveIntensity,
    wireframe: Boolean(options.globalWireframe || obj.material.wireframe),
    transparent: !useClay && obj.material.opacity < 0.99,
    opacity: useClay ? 1 : obj.material.opacity,
  });

  const mesh = new THREE.Mesh(geometry, material);
  mesh.name = obj.name;
  mesh.userData.objectId = obj.id;
  mesh.position.set(
    obj.transform.position[0],
    obj.transform.position[1],
    obj.transform.position[2],
  );
  mesh.rotation.set(
    degToRad(obj.transform.rotation[0]),
    degToRad(obj.transform.rotation[1]),
    degToRad(obj.transform.rotation[2]),
    'XYZ',
  );
  mesh.scale.set(
    obj.transform.scale[0],
    obj.transform.scale[1],
    obj.transform.scale[2],
  );
  mesh.castShadow = true;
  mesh.receiveShadow = true;
  mesh.updateMatrix();
  mesh.updateMatrixWorld(true);
  return mesh;
}

export function buildThreeSceneGroup(
  project: SceneProject,
  options: { readonly clayOverride?: boolean } = {},
): THREE.Group {
  const group = new THREE.Group();
  group.name = project.name || 'NewEra3DScene';
  for (const obj of project.objects) {
    if (!obj.visible) continue;
    group.add(buildMeshFromSceneObject(obj, options));
  }
  group.updateMatrixWorld(true);
  return group;
}

function disposeGroup(group: THREE.Group): void {
  group.traverse((child) => {
    if (child instanceof THREE.Mesh) {
      child.geometry.dispose();
      if (Array.isArray(child.material)) {
        for (const m of child.material) m.dispose();
      } else {
        child.material.dispose();
      }
    }
  });
}

/**
 * Pure, deterministic Wavefront .obj exporter that transforms every visible
 * parametric mesh into world space with valid 1-indexed vertex & normal faces.
 */
export function exportSceneToObj(project: SceneProject): string {
  const lines: string[] = [
    `# 3D New Era AI — Wavefront OBJ Export`,
    `# Scene: ${project.name}`,
    `# Objects: ${project.objects.filter((o) => o.visible).length}`,
    '',
  ];

  let vertexOffset = 1;
  let normalOffset = 1;

  const visibleObjects = project.objects.filter((obj) => obj.visible);
  const posVec = new THREE.Vector3();
  const normVec = new THREE.Vector3();
  const matrix = new THREE.Matrix4();
  const normalMatrix = new THREE.Matrix3();
  const euler = new THREE.Euler();
  const quat = new THREE.Quaternion();
  const translation = new THREE.Vector3();
  const scale = new THREE.Vector3();

  visibleObjects.forEach((obj, objIdx) => {
    const geom = buildThreeGeometry(obj.geometry);
    if (!geom.getAttribute('normal')) {
      geom.computeVertexNormals();
    }

    translation.set(
      obj.transform.position[0],
      obj.transform.position[1],
      obj.transform.position[2],
    );
    euler.set(
      degToRad(obj.transform.rotation[0]),
      degToRad(obj.transform.rotation[1]),
      degToRad(obj.transform.rotation[2]),
      'XYZ',
    );
    quat.setFromEuler(euler);
    scale.set(obj.transform.scale[0], obj.transform.scale[1], obj.transform.scale[2]);
    matrix.compose(translation, quat, scale);
    normalMatrix.getNormalMatrix(matrix);

    const posAttr = geom.getAttribute('position');
    const normAttr = geom.getAttribute('normal');
    const indexAttr = geom.getIndex();

    lines.push(`o ${sanitizeObjGroupName(obj.name, objIdx)}`);

    for (let i = 0; i < posAttr.count; i += 1) {
      posVec.fromBufferAttribute(posAttr, i).applyMatrix4(matrix);
      lines.push(
        `v ${posVec.x.toFixed(4)} ${posVec.y.toFixed(4)} ${posVec.z.toFixed(4)}`,
      );
    }

    const hasNormals = Boolean(normAttr && normAttr.count === posAttr.count);
    if (hasNormals && normAttr) {
      for (let i = 0; i < normAttr.count; i += 1) {
        normVec.fromBufferAttribute(normAttr, i).applyMatrix3(normalMatrix).normalize();
        lines.push(
          `vn ${normVec.x.toFixed(4)} ${normVec.y.toFixed(4)} ${normVec.z.toFixed(4)}`,
        );
      }
    }

    const pushFace = (a: number, b: number, c: number) => {
      const va = a + vertexOffset;
      const vb = b + vertexOffset;
      const vc = c + vertexOffset;
      if (hasNormals) {
        const na = a + normalOffset;
        const nb = b + normalOffset;
        const nc = c + normalOffset;
        lines.push(`f ${va}//${na} ${vb}//${nb} ${vc}//${nc}`);
      } else {
        lines.push(`f ${va} ${vb} ${vc}`);
      }
    };

    if (indexAttr) {
      for (let i = 0; i + 2 < indexAttr.count; i += 3) {
        pushFace(indexAttr.getX(i), indexAttr.getX(i + 1), indexAttr.getX(i + 2));
      }
    } else {
      for (let i = 0; i + 2 < posAttr.count; i += 3) {
        pushFace(i, i + 1, i + 2);
      }
    }

    vertexOffset += posAttr.count;
    if (hasNormals && normAttr) {
      normalOffset += normAttr.count;
    }

    geom.dispose();
    lines.push('');
  });

  return lines.join('\n');
}

/**
 * Exports all visible PBR meshes via Three.js GLTFExporter to binary GLB or JSON GLTF.
 */
export async function exportSceneToGltf(
  project: SceneProject,
  options: { readonly binary?: boolean } = { binary: true },
): Promise<ArrayBuffer | string> {
  const binary = options.binary ?? true;
  const group = buildThreeSceneGroup(project);
  const exporter = new GLTFExporter();

  try {
    return await new Promise<ArrayBuffer | string>((resolve, reject) => {
      exporter.parse(
        group,
        (result) => {
          if (result instanceof ArrayBuffer) {
            resolve(result);
          } else {
            resolve(JSON.stringify(result, null, 2));
          }
        },
        (err) => {
          reject(err instanceof Error ? err : new Error(String(err)));
        },
        { binary },
      );
    });
  } finally {
    disposeGroup(group);
  }
}

export interface SerializedSceneBackup {
  readonly schema: 'newera3d.scene.v1';
  readonly exportedAt: string;
  readonly project: SceneProject;
}

export function serializeSceneProject(
  project: SceneProject,
  exportedAt = new Date().toISOString(),
): string {
  const payload: SerializedSceneBackup = {
    schema: 'newera3d.scene.v1',
    exportedAt,
    project,
  };
  return JSON.stringify(payload, null, 2);
}

export function parseSceneBackupJson(rawText: string): SceneProject | null {
  let parsed: unknown;
  try {
    parsed = JSON.parse(rawText);
  } catch {
    return null;
  }

  if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
    return null;
  }

  const root = parsed as Record<string, unknown>;
  const candidate =
    root.project && typeof root.project === 'object' && !Array.isArray(root.project)
      ? (root.project as Record<string, unknown>)
      : root;

  if (!Array.isArray(candidate.objects)) {
    return null;
  }

  const objects: SceneObject[] = [];
  for (let i = 0; i < candidate.objects.length && objects.length < 64; i += 1) {
    const item = candidate.objects[i];
    if (!item || typeof item !== 'object' || Array.isArray(item)) continue;
    objects.push(normalizeSceneObject(item as Record<string, unknown>, i));
  }

  const now = new Date().toISOString();
  const presetRaw = typeof candidate.lightingPreset === 'string' ? candidate.lightingPreset : '';
  const lightingPreset: LightingPresetId = (
    LIGHTING_PRESET_IDS as readonly string[]
  ).includes(presetRaw)
    ? (presetRaw as LightingPresetId)
    : 'studio-day';

  let customLighting: SceneProject['customLighting'];
  if (
    candidate.customLighting &&
    typeof candidate.customLighting === 'object' &&
    !Array.isArray(candidate.customLighting)
  ) {
    const cl = candidate.customLighting as Record<string, unknown>;
    customLighting = {
      ...(typeof cl.background === 'string'
        ? { background: sanitizeHexColor(cl.background, '#ece7dc') }
        : {}),
      ...(typeof cl.ambientColor === 'string'
        ? { ambientColor: sanitizeHexColor(cl.ambientColor, '#ffffff') }
        : {}),
      ...(typeof cl.ambientIntensity === 'number'
        ? { ambientIntensity: clampNumber(cl.ambientIntensity, 0, 3) }
        : {}),
      ...(typeof cl.keyColor === 'string'
        ? { keyColor: sanitizeHexColor(cl.keyColor, '#fff6e8') }
        : {}),
      ...(typeof cl.keyIntensity === 'number'
        ? { keyIntensity: clampNumber(cl.keyIntensity, 0, 5) }
        : {}),
      ...(typeof cl.rimColor === 'string'
        ? { rimColor: sanitizeHexColor(cl.rimColor, '#9ab7ff') }
        : {}),
      ...(typeof cl.rimIntensity === 'number'
        ? { rimIntensity: clampNumber(cl.rimIntensity, 0, 5) }
        : {}),
      ...(typeof cl.fillColor === 'string'
        ? { fillColor: sanitizeHexColor(cl.fillColor, '#e8eefc') }
        : {}),
      ...(typeof cl.fillIntensity === 'number'
        ? { fillIntensity: clampNumber(cl.fillIntensity, 0, 4) }
        : {}),
    };
  }

  return {
    id:
      typeof candidate.id === 'string' && candidate.id.trim()
        ? candidate.id.trim()
        : createId('proj'),
    name:
      typeof candidate.name === 'string' && candidate.name.trim()
        ? candidate.name.trim().slice(0, 80)
        : 'Imported 3D Scene',
    description:
      typeof candidate.description === 'string'
        ? candidate.description.trim().slice(0, 240)
        : 'Imported from JSON scene backup.',
    lightingPreset,
    ...(customLighting ? { customLighting } : {}),
    objects,
    createdAt:
      typeof candidate.createdAt === 'string' && candidate.createdAt ? candidate.createdAt : now,
    updatedAt: now,
  };
}

export function slugifyFilename(name: string): string {
  const slug = name
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
  return slug || '3d-scene';
}

export function triggerBrowserDownload(
  content: BlobPart,
  filename: string,
  mimeType: string,
): void {
  const blob = new Blob([content], { type: mimeType });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
