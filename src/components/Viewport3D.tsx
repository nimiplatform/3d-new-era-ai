import { Box, Eye, Grid3x3, RotateCw } from 'lucide-react';
import { useEffect, useMemo, useRef, useState } from 'react';
import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { buildMeshFromSceneObject } from '../scene3d/exporters';
import { computeSceneBounds, estimateSceneTriangles } from '../scene3d/geometry';
import { LIGHTING_PRESETS, resolveEffectiveLighting } from '../scene3d/presets';
import {
  LIGHTING_PRESET_IDS,
  type CameraPresetId,
  type LightingPresetId,
  type SceneObject,
  type SceneProject,
} from '../scene3d/types';

interface Viewport3DProps {
  readonly project: SceneProject;
  readonly selectedObjectId: string | null;
  readonly onSelectObject: (id: string | null) => void;
  readonly onChangeLightingPreset: (preset: LightingPresetId) => void;
}

interface ThreeRuntimeHandles {
  renderer: THREE.WebGLRenderer;
  scene: THREE.Scene;
  camera: THREE.PerspectiveCamera;
  controls: OrbitControls;
  objectGroup: THREE.Group;
  selectionHelper: THREE.BoxHelper | null;
  gridHelper: THREE.GridHelper;
  groundMesh: THREE.Mesh;
  hemiLight: THREE.HemisphereLight;
  keyLight: THREE.DirectionalLight;
  rimLight: THREE.DirectionalLight;
  fillLight: THREE.DirectionalLight;
  raycaster: THREE.Raycaster;
  pointer: THREE.Vector2;
  rafId: number;
}

function getCameraCoords(
  preset: CameraPresetId,
  center: readonly [number, number, number],
  radius: number,
): { pos: [number, number, number]; target: [number, number, number] } {
  const dist = Math.max(5.5, radius * 2.25);
  const [cx, cy, cz] = center;
  if (preset === 'front') {
    return {
      pos: [cx, cy + dist * 0.12, cz + dist * 1.15],
      target: [cx, cy, cz],
    };
  }
  if (preset === 'top') {
    return {
      pos: [cx, cy + dist * 1.45, cz + 0.01],
      target: [cx, cy, cz],
    };
  }
  return {
    pos: [cx + dist * 0.85, cy + dist * 0.68, cz + dist * 0.92],
    target: [cx, cy, cz],
  };
}

function canCreateWebGLContext(): boolean {
  if (typeof window === 'undefined' || typeof document === 'undefined') return false;
  if (typeof navigator !== 'undefined' && /jsdom/i.test(navigator.userAgent)) {
    return false;
  }
  try {
    const testCanvas = document.createElement('canvas');
    const gl =
      testCanvas.getContext('webgl2') ||
      testCanvas.getContext('webgl') ||
      testCanvas.getContext('experimental-webgl');
    return Boolean(gl);
  } catch {
    return false;
  }
}

function disposeObjectGroup(group: THREE.Group): void {
  while (group.children.length > 0) {
    const child = group.children[0]!;
    group.remove(child);
    if (child instanceof THREE.Mesh) {
      child.geometry.dispose();
      if (Array.isArray(child.material)) {
        for (const mat of child.material) mat.dispose();
      } else {
        child.material.dispose();
      }
    }
  }
}

function IsometricSvgFallback({
  project,
  selectedObjectId,
  cameraPreset,
  globalWireframe,
  onSelectObject,
}: {
  readonly project: SceneProject;
  readonly selectedObjectId: string | null;
  readonly cameraPreset: CameraPresetId;
  readonly globalWireframe: boolean;
  readonly onSelectObject: (id: string | null) => void;
}) {
  const lighting = resolveEffectiveLighting(project);
  const visibleObjects = project.objects.filter((o) => o.visible);

  const projected = useMemo(() => {
    const scale = 36;
    const cx = 320;
    const cy = 225;

    const projectPoint = (x: number, y: number, z: number): [number, number, number] => {
      if (cameraPreset === 'front') {
        return [cx + x * scale, cy - y * scale + 35, z];
      }
      if (cameraPreset === 'top') {
        return [cx + x * scale, cy + z * scale, y];
      }
      const ix = cx + (x - z) * 0.866 * scale;
      const iy = cy + (x + z) * 0.45 * scale - y * scale + 30;
      return [ix, iy, x + z - y * 0.2];
    };

    return visibleObjects
      .map((obj) => {
        const [px, py, pz] = obj.transform.position;
        const [sx, sy, sz] = obj.transform.scale;
        const [screenX, screenY, depth] = projectPoint(px, py, pz);
        const w = Math.max(16, Math.min(120, Math.max(sx, sz) * 28));
        const h = Math.max(16, Math.min(120, sy * 28));
        return { obj, screenX, screenY, depth, w, h };
      })
      .sort((a, b) => a.depth - b.depth);
  }, [visibleObjects, cameraPreset]);

  const isDarkBg = lighting.id === 'neon-cyber' || lighting.id === 'sunset-warm';

  return (
    <svg
      viewBox="0 0 640 420"
      className="w-full h-full select-none"
      style={{ backgroundColor: lighting.background }}
      role="img"
      aria-label={`Interactive 3D blueprint preview of ${project.name}`}
      data-testid="scene3d-fallback-svg"
      onClick={(e) => {
        if (e.target === e.currentTarget) onSelectObject(null);
      }}
    >
      {/* Blueprint studio grid */}
      <g opacity={isDarkBg ? 0.35 : 0.45} stroke={lighting.gridPrimary} strokeWidth="1">
        {Array.from({ length: 11 }, (_, idx) => {
          const offset = (idx - 5) * 34;
          if (cameraPreset === 'top') {
            return (
              <g key={idx}>
                <line x1={80} y1={210 + offset} x2={560} y2={210 + offset} />
                <line x1={320 + offset} y1={40} x2={320 + offset} y2={380} />
              </g>
            );
          }
          return (
            <g key={idx}>
              <line
                x1={320 - 210 + offset * 0.86}
                y1={255 + 110 + offset * 0.45}
                x2={320 + 210 + offset * 0.86}
                y2={255 - 110 + offset * 0.45}
              />
              <line
                x1={320 - 210 - offset * 0.86}
                y1={255 - 110 + offset * 0.45}
                x2={320 + 210 - offset * 0.86}
                y2={255 + 110 + offset * 0.45}
              />
            </g>
          );
        })}
      </g>

      {/* Projected parametric objects */}
      {projected.map(({ obj, screenX, screenY, w, h }) => {
        const isSelected = obj.id === selectedObjectId;
        const fill = lighting.clayOverride ? '#dedad1' : obj.material.color;
        const wire = globalWireframe || obj.material.wireframe;
        const stroke = isSelected
          ? '#2446d8'
          : wire
            ? fill
            : isDarkBg
              ? 'rgba(255,255,255,0.28)'
              : 'rgba(22,21,19,0.32)';
        const strokeWidth = isSelected ? 2.6 : wire ? 1.8 : 1.1;

        return (
          <g
            key={obj.id}
            transform={`translate(${screenX}, ${screenY})`}
            onClick={(e) => {
              e.stopPropagation();
              onSelectObject(obj.id);
            }}
            className="cursor-pointer"
          >
            {obj.geometry === 'sphere' ? (
              <circle
                cx={0}
                cy={0}
                r={Math.max(w, h) * 0.44}
                fill={wire ? 'none' : fill}
                fillOpacity={obj.material.opacity}
                stroke={stroke}
                strokeWidth={strokeWidth}
              />
            ) : obj.geometry === 'cone' ? (
              <polygon
                points={`0,${-h * 0.55} ${-w * 0.48},${h * 0.48} ${w * 0.48},${h * 0.48}`}
                fill={wire ? 'none' : fill}
                fillOpacity={obj.material.opacity}
                stroke={stroke}
                strokeWidth={strokeWidth}
              />
            ) : obj.geometry === 'torus' || obj.geometry === 'torusKnot' ? (
              <ellipse
                cx={0}
                cy={0}
                rx={w * 0.5}
                ry={h * 0.36}
                fill="none"
                stroke={isSelected ? '#2446d8' : fill}
                strokeWidth={Math.max(5, Math.min(11, w * 0.16))}
              />
            ) : obj.geometry === 'arch' ? (
              <path
                d={`M ${-w * 0.5} ${h * 0.5} L ${-w * 0.5} ${-h * 0.5} L ${w * 0.5} ${-h * 0.5} L ${w * 0.5} ${h * 0.5} L ${w * 0.24} ${h * 0.5} L ${w * 0.24} 0 A ${w * 0.24} ${w * 0.24} 0 0 0 ${-w * 0.24} 0 L ${-w * 0.24} ${h * 0.5} Z`}
                fill={wire ? 'none' : fill}
                fillOpacity={obj.material.opacity}
                stroke={stroke}
                strokeWidth={strokeWidth}
              />
            ) : (
              <rect
                x={-w * 0.5}
                y={-h * 0.5}
                width={w}
                height={h}
                rx={obj.geometry === 'cylinder' ? 8 : 3}
                fill={wire ? 'none' : fill}
                fillOpacity={obj.material.opacity}
                stroke={stroke}
                strokeWidth={strokeWidth}
              />
            )}
            {isSelected ? (
              <rect
                x={-w * 0.58}
                y={-h * 0.58}
                width={w * 1.16}
                height={h * 1.16}
                rx={4}
                fill="none"
                stroke="#7d93ff"
                strokeWidth="1.6"
                strokeDasharray="4 3"
              />
            ) : null}
          </g>
        );
      })}
    </svg>
  );
}

export function Viewport3D({
  project,
  selectedObjectId,
  onSelectObject,
  onChangeLightingPreset,
}: Viewport3DProps) {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const threeRef = useRef<ThreeRuntimeHandles | null>(null);
  const onSelectRef = useRef(onSelectObject);
  onSelectRef.current = onSelectObject;

  const [webglReady, setWebglReady] = useState<boolean>(() => canCreateWebGLContext());
  const [cameraPreset, setCameraPreset] = useState<CameraPresetId>('iso');
  const [globalWireframe, setGlobalWireframe] = useState(false);
  const [autoRotate, setAutoRotate] = useState(false);

  const bounds = useMemo(() => computeSceneBounds(project.objects), [project.objects]);
  const triangles = useMemo(() => estimateSceneTriangles(project.objects), [project.objects]);
  const visibleCount = useMemo(
    () => project.objects.filter((o) => o.visible).length,
    [project.objects],
  );
  const lighting = useMemo(() => resolveEffectiveLighting(project), [project]);

  // Mount Three.js WebGL renderer once if WebGL is supported
  useEffect(() => {
    const container = containerRef.current;
    if (!container || !webglReady) return;

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({
        antialias: true,
        alpha: false,
        preserveDrawingBuffer: true,
      });
    } catch {
      setWebglReady(false);
      return;
    }

    const width = Math.max(container.clientWidth, 320);
    const height = Math.max(container.clientHeight, 240);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
    renderer.setSize(width, height);
    renderer.shadowMap.enabled = true;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = 1.05;
    renderer.domElement.style.display = 'block';
    renderer.domElement.style.width = '100%';
    renderer.domElement.style.height = '100%';

    container.innerHTML = '';
    container.appendChild(renderer.domElement);

    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(44, width / height, 0.1, 160);
    camera.position.set(7.5, 5.8, 8.2);

    const controls = new OrbitControls(camera, renderer.domElement);
    controls.enableDamping = true;
    controls.dampingFactor = 0.07;
    controls.maxDistance = 60;
    controls.minDistance = 1.6;
    controls.target.set(0, 1.3, 0);
    controls.update();

    const hemiLight = new THREE.HemisphereLight('#ffffff', '#d9d2c4', 0.9);
    scene.add(hemiLight);

    const keyLight = new THREE.DirectionalLight('#fff6e8', 2.1);
    keyLight.position.set(7, 12, 8);
    keyLight.castShadow = true;
    keyLight.shadow.mapSize.width = 1024;
    keyLight.shadow.mapSize.height = 1024;
    keyLight.shadow.camera.near = 0.5;
    keyLight.shadow.camera.far = 42;
    keyLight.shadow.camera.left = -10;
    keyLight.shadow.camera.right = 10;
    keyLight.shadow.camera.top = 10;
    keyLight.shadow.camera.bottom = -10;
    keyLight.shadow.bias = -0.0005;
    scene.add(keyLight);

    const rimLight = new THREE.DirectionalLight('#9ab7ff', 0.95);
    rimLight.position.set(-8, 7, -7);
    scene.add(rimLight);

    const fillLight = new THREE.DirectionalLight('#e8eefc', 0.55);
    fillLight.position.set(-6, 4, 6);
    scene.add(fillLight);

    const groundGeom = new THREE.PlaneGeometry(48, 48);
    const groundMat = new THREE.ShadowMaterial({ opacity: 0.22 });
    const groundMesh = new THREE.Mesh(groundGeom, groundMat);
    groundMesh.rotation.x = -Math.PI / 2;
    groundMesh.position.y = -0.002;
    groundMesh.receiveShadow = true;
    scene.add(groundMesh);

    const gridHelper = new THREE.GridHelper(24, 24, '#9d9586', '#cfc8b9');
    scene.add(gridHelper);

    const objectGroup = new THREE.Group();
    scene.add(objectGroup);

    const raycaster = new THREE.Raycaster();
    const pointer = new THREE.Vector2();

    let pointerDownPos: { x: number; y: number } | null = null;
    const handlePointerDown = (event: PointerEvent) => {
      pointerDownPos = { x: event.clientX, y: event.clientY };
    };
    const handlePointerUp = (event: PointerEvent) => {
      if (!pointerDownPos) return;
      const dist = Math.hypot(event.clientX - pointerDownPos.x, event.clientY - pointerDownPos.y);
      pointerDownPos = null;
      if (dist > 5) return; // Was an orbit drag, not a click

      const rect = renderer.domElement.getBoundingClientRect();
      if (rect.width === 0 || rect.height === 0) return;
      pointer.x = ((event.clientX - rect.left) / rect.width) * 2 - 1;
      pointer.y = -((event.clientY - rect.top) / rect.height) * 2 + 1;
      raycaster.setFromCamera(pointer, camera);
      const hits = raycaster.intersectObjects(objectGroup.children, false);
      if (hits.length > 0) {
        const hitId = hits[0]!.object.userData.objectId;
        if (typeof hitId === 'string') {
          onSelectRef.current(hitId);
          return;
        }
      }
      onSelectRef.current(null);
    };

    renderer.domElement.addEventListener('pointerdown', handlePointerDown);
    renderer.domElement.addEventListener('pointerup', handlePointerUp);

    const handles: ThreeRuntimeHandles = {
      renderer,
      scene,
      camera,
      controls,
      objectGroup,
      selectionHelper: null,
      gridHelper,
      groundMesh,
      hemiLight,
      keyLight,
      rimLight,
      fillLight,
      raycaster,
      pointer,
      rafId: 0,
    };
    threeRef.current = handles;

    const animate = () => {
      handles.rafId = window.requestAnimationFrame(animate);
      handles.controls.update();
      handles.renderer.render(handles.scene, handles.camera);
    };
    animate();

    const resizeObserver =
      typeof ResizeObserver !== 'undefined'
        ? new ResizeObserver((entries) => {
            for (const entry of entries) {
              const w = Math.max(Math.floor(entry.contentRect.width), 160);
              const h = Math.max(Math.floor(entry.contentRect.height), 160);
              handles.camera.aspect = w / h;
              handles.camera.updateProjectionMatrix();
              handles.renderer.setSize(w, h);
            }
          })
        : null;
    resizeObserver?.observe(container);

    return () => {
      window.cancelAnimationFrame(handles.rafId);
      resizeObserver?.disconnect();
      renderer.domElement.removeEventListener('pointerdown', handlePointerDown);
      renderer.domElement.removeEventListener('pointerup', handlePointerUp);
      if (handles.selectionHelper) {
        handles.scene.remove(handles.selectionHelper);
        handles.selectionHelper.dispose();
      }
      disposeObjectGroup(handles.objectGroup);
      handles.gridHelper.geometry.dispose();
      if (Array.isArray(handles.gridHelper.material)) {
        for (const m of handles.gridHelper.material) m.dispose();
      } else {
        handles.gridHelper.material.dispose();
      }
      handles.groundMesh.geometry.dispose();
      (handles.groundMesh.material as THREE.Material).dispose();
      handles.controls.dispose();
      handles.renderer.dispose();
      threeRef.current = null;
    };
  }, [webglReady]);

  // Sync lighting, grid, objects, and selection frame
  useEffect(() => {
    const handles = threeRef.current;
    if (!handles) return;

    handles.scene.background = new THREE.Color(lighting.background);
    handles.scene.fog = new THREE.Fog(lighting.fogColor, lighting.fogNear, lighting.fogFar);

    handles.hemiLight.color.set(lighting.ambientColor);
    handles.hemiLight.groundColor.set(lighting.groundColor);
    handles.hemiLight.intensity = lighting.ambientIntensity;

    handles.keyLight.color.set(lighting.keyColor);
    handles.keyLight.intensity = lighting.keyIntensity;
    handles.keyLight.position.set(...lighting.keyPosition);

    handles.rimLight.color.set(lighting.rimColor);
    handles.rimLight.intensity = lighting.rimIntensity;
    handles.rimLight.position.set(...lighting.rimPosition);

    handles.fillLight.color.set(lighting.fillColor);
    handles.fillLight.intensity = lighting.fillIntensity;
    handles.fillLight.position.set(...lighting.fillPosition);

    // Refresh grid colors to harmonize with lighting preset
    handles.scene.remove(handles.gridHelper);
    handles.gridHelper.geometry.dispose();
    if (Array.isArray(handles.gridHelper.material)) {
      for (const m of handles.gridHelper.material) m.dispose();
    } else {
      handles.gridHelper.material.dispose();
    }
    const nextGrid = new THREE.GridHelper(
      24,
      24,
      new THREE.Color(lighting.gridPrimary),
      new THREE.Color(lighting.gridSecondary),
    );
    handles.gridHelper = nextGrid;
    handles.scene.add(nextGrid);

    // Rebuild scene meshes cleanly
    disposeObjectGroup(handles.objectGroup);
    if (handles.selectionHelper) {
      handles.scene.remove(handles.selectionHelper);
      handles.selectionHelper.dispose();
      handles.selectionHelper = null;
    }

    let selectedMesh: THREE.Mesh | null = null;
    for (const obj of project.objects) {
      if (!obj.visible) continue;
      const mesh = buildMeshFromSceneObject(obj, {
        clayOverride: lighting.clayOverride,
        globalWireframe,
      });
      handles.objectGroup.add(mesh);
      if (obj.id === selectedObjectId) {
        selectedMesh = mesh;
      }
    }

    if (selectedMesh) {
      const boxHelper = new THREE.BoxHelper(selectedMesh, 0x4f74ff);
      handles.selectionHelper = boxHelper;
      handles.scene.add(boxHelper);
    }
  }, [project.objects, selectedObjectId, lighting, globalWireframe]);

  // Sync autoRotate toggle
  useEffect(() => {
    const handles = threeRef.current;
    if (!handles) return;
    handles.controls.autoRotate = autoRotate;
    handles.controls.autoRotateSpeed = 1.6;
  }, [autoRotate]);

  // Sync camera preset & project switch framing
  const applyCameraPreset = (preset: CameraPresetId) => {
    setCameraPreset(preset);
    const handles = threeRef.current;
    if (!handles) return;
    const { pos, target } = getCameraCoords(preset, bounds.center, bounds.radius);
    handles.camera.position.set(...pos);
    handles.controls.target.set(...target);
    handles.controls.update();
  };

  useEffect(() => {
    const handles = threeRef.current;
    if (!handles) return;
    const { pos, target } = getCameraCoords('iso', bounds.center, bounds.radius);
    handles.camera.position.set(...pos);
    handles.controls.target.set(...target);
    handles.controls.update();
    setCameraPreset('iso');
    // Only re-frame automatically when switching projects
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [project.id]);

  return (
    <section
      className="relative flex-1 min-w-0 h-full overflow-hidden flex flex-col"
      data-testid="scene3d-viewport"
      aria-label="Interactive 3D Viewport"
    >
      {/* Top Floating Viewport Controls */}
      <div className="pointer-events-none absolute top-3 left-3 right-3 z-10 flex flex-wrap items-center justify-between gap-2">
        <div
          className="pointer-events-auto inline-flex items-center gap-1 p-1 rounded-lg border shadow-sm backdrop-blur-md"
          style={{
            backgroundColor: 'color-mix(in srgb, var(--ne-surface) 88%, transparent)',
            borderColor: 'var(--ne-rule)',
          }}
        >
          {(['iso', 'front', 'top'] as const).map((preset) => (
            <button
              key={preset}
              type="button"
              onClick={() => applyCameraPreset(preset)}
              className="px-2.5 py-1 rounded-md text-xs font-medium uppercase tracking-wide cursor-pointer transition-colors"
              style={
                cameraPreset === preset
                  ? {
                      backgroundColor: 'var(--ne-accent)',
                      color: 'var(--ne-accent-fg)',
                    }
                  : { color: 'var(--ne-ink-secondary)' }
              }
              data-testid={`scene3d-camera-${preset}-btn`}
            >
              {preset}
            </button>
          ))}
          <span
            className="mx-0.5 h-4 w-px"
            style={{ backgroundColor: 'var(--ne-rule-strong)' }}
          />
          <button
            type="button"
            onClick={() => setGlobalWireframe((prev) => !prev)}
            className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md text-xs font-medium cursor-pointer transition-colors"
            style={
              globalWireframe
                ? {
                    backgroundColor: 'var(--ne-accent-soft)',
                    color: 'var(--ne-accent)',
                  }
                : { color: 'var(--ne-ink-secondary)' }
            }
            aria-pressed={globalWireframe}
            data-testid="scene3d-wireframe-toggle"
            title="Toggle shaded / wireframe rendering"
          >
            <Grid3x3 className="w-3.5 h-3.5" />
            <span>{globalWireframe ? 'Wireframe' : 'Shaded'}</span>
          </button>
          <button
            type="button"
            onClick={() => setAutoRotate((prev) => !prev)}
            className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-md text-xs font-medium cursor-pointer transition-colors"
            style={
              autoRotate
                ? {
                    backgroundColor: 'var(--ne-accent-soft)',
                    color: 'var(--ne-accent)',
                  }
                : { color: 'var(--ne-ink-secondary)' }
            }
            aria-pressed={autoRotate}
            data-testid="scene3d-autorotate-toggle"
            title="Toggle turntable auto-rotate"
          >
            <RotateCw className="w-3.5 h-3.5" />
            <span>Spin</span>
          </button>
        </div>

        {/* Lighting Preset Quick Pills */}
        <div
          className="pointer-events-auto inline-flex items-center gap-1 p-1 rounded-lg border shadow-sm backdrop-blur-md"
          style={{
            backgroundColor: 'color-mix(in srgb, var(--ne-surface) 88%, transparent)',
            borderColor: 'var(--ne-rule)',
          }}
        >
          {LIGHTING_PRESET_IDS.map((presetId) => {
            const cfg = LIGHTING_PRESETS[presetId];
            const active = project.lightingPreset === presetId;
            return (
              <button
                key={presetId}
                type="button"
                onClick={() => onChangeLightingPreset(presetId)}
                className="inline-flex items-center gap-1.5 px-2 py-1 rounded-md text-xs font-medium cursor-pointer transition-colors"
                style={
                  active
                    ? {
                        backgroundColor: 'var(--ne-accent)',
                        color: 'var(--ne-accent-fg)',
                      }
                    : { color: 'var(--ne-ink-secondary)' }
                }
                data-testid={`scene3d-lighting-${presetId}-btn`}
                title={cfg.description}
              >
                <span
                  className="w-2.5 h-2.5 rounded-full border border-black/20 shrink-0"
                  style={{ backgroundColor: cfg.keyColor }}
                />
                <span className="hidden sm:inline">{cfg.label}</span>
              </button>
            );
          })}
        </div>
      </div>

      {/* Live WebGL Canvas OR Clean Isometric Blueprint Fallback */}
      {webglReady ? (
        <div ref={containerRef} className="w-full h-full cursor-grab active:cursor-grabbing" />
      ) : (
        <div className="w-full h-full">
          <IsometricSvgFallback
            project={project}
            selectedObjectId={selectedObjectId}
            cameraPreset={cameraPreset}
            globalWireframe={globalWireframe}
            onSelectObject={onSelectObject}
          />
        </div>
      )}

      {/* Bottom Viewport Dimension & Geometry Readout */}
      <div className="pointer-events-none absolute bottom-3 left-3 right-3 z-10 flex flex-wrap items-center justify-between gap-2 text-xs">
        <div
          className="px-2.5 py-1 rounded-md border backdrop-blur-md flex items-center gap-2 ne-mono"
          style={{
            backgroundColor: 'color-mix(in srgb, var(--ne-surface) 86%, transparent)',
            borderColor: 'var(--ne-rule)',
            color: 'var(--ne-graphite)',
          }}
        >
          <Box className="w-3.5 h-3.5" style={{ color: 'var(--ne-accent)' }} />
          <span>
            {visibleCount} visible · ~{triangles.toLocaleString()} tris
          </span>
          <span className="hidden md:inline opacity-50">|</span>
          <span className="hidden md:inline">
            Bounds {bounds.size[0].toFixed(1)} × {bounds.size[1].toFixed(1)} ×{' '}
            {bounds.size[2].toFixed(1)} m
          </span>
        </div>

        <div
          className="px-2.5 py-1 rounded-md border backdrop-blur-md hidden sm:flex items-center gap-1.5"
          style={{
            backgroundColor: 'color-mix(in srgb, var(--ne-surface) 86%, transparent)',
            borderColor: 'var(--ne-rule)',
            color: 'var(--ne-graphite)',
          }}
        >
          <Eye className="w-3.5 h-3.5" />
          <span>
            {webglReady
              ? 'Drag to orbit · Right-drag pan · Scroll zoom · Click mesh'
              : 'Blueprint isometric fallback · Click mesh to inspect'}
          </span>
        </div>
      </div>
    </section>
  );
}
