import { ArrowDownToLine, Copy, Palette, RotateCcw, Sliders, Sun, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { GEOMETRY_HALF_EXTENTS, clampNumber, roundNumber } from '../scene3d/geometry';
import { LIGHTING_PRESETS, resolveEffectiveLighting } from '../scene3d/presets';
import {
  GEOMETRY_KINDS,
  GEOMETRY_LABELS,
  LIGHTING_PRESET_IDS,
  type GeometryKind,
  type LightingPresetId,
  type LightingTweaks,
  type SceneObject,
  type SceneProject,
  type Vec3,
} from '../scene3d/types';

interface InspectorPanelProps {
  readonly project: SceneProject;
  readonly selectedObject: SceneObject | null;
  readonly onUpdateObject: (
    objectId: string,
    updater: (obj: SceneObject) => SceneObject,
  ) => void;
  readonly onDuplicateObject: (objectId: string) => void;
  readonly onDeleteObject: (objectId: string) => void;
  readonly onRenameProject: (name: string) => void;
  readonly onChangeLightingPreset: (preset: LightingPresetId) => void;
  readonly onUpdateCustomLighting: (tweaks: LightingTweaks | undefined) => void;
}

const AXES: readonly { label: string; idx: 0 | 1 | 2; color: string }[] = [
  { label: 'X', idx: 0, color: '#d9534f' },
  { label: 'Y', idx: 1, color: '#2ea06b' },
  { label: 'Z', idx: 2, color: '#3b6fe0' },
];

export function InspectorPanel({
  project,
  selectedObject,
  onUpdateObject,
  onDuplicateObject,
  onDeleteObject,
  onRenameProject,
  onChangeLightingPreset,
  onUpdateCustomLighting,
}: InspectorPanelProps) {
  const [tab, setTab] = useState<'object' | 'lighting'>('object');
  const effectiveLighting = resolveEffectiveLighting(project);

  const updateVec = (
    field: 'position' | 'rotation' | 'scale',
    axisIdx: 0 | 1 | 2,
    raw: string,
  ) => {
    if (!selectedObject) return;
    const parsed = Number(raw);
    if (!Number.isFinite(parsed)) return;
    const bounds =
      field === 'position'
        ? [-40, 40]
        : field === 'rotation'
          ? [-360, 360]
          : [0.05, 25];
    const clamped = roundNumber(clampNumber(parsed, bounds[0]!, bounds[1]!), 2);
    onUpdateObject(selectedObject.id, (obj) => {
      const nextVec: Vec3 = [...obj.transform[field]] as Vec3;
      nextVec[axisIdx] = clamped;
      return {
        ...obj,
        transform: {
          ...obj.transform,
          [field]: nextVec,
        },
      };
    });
  };

  const handleDropToFloor = () => {
    if (!selectedObject) return;
    const halfY = GEOMETRY_HALF_EXTENTS[selectedObject.geometry][1];
    const floorY = roundNumber(halfY * Math.abs(selectedObject.transform.scale[1]), 2);
    onUpdateObject(selectedObject.id, (obj) => ({
      ...obj,
      transform: {
        ...obj.transform,
        position: [obj.transform.position[0], floorY, obj.transform.position[2]],
      },
    }));
  };

  return (
    <aside
      className="w-72 lg:w-80 shrink-0 h-full border-l flex flex-col overflow-hidden ne-surface"
      aria-label="Parametric Object and Lighting Inspector"
    >
      {/* Inspector Mode Tabs */}
      <div
        className="grid grid-cols-2 border-b text-xs font-semibold"
        style={{ borderColor: 'var(--ne-rule)' }}
      >
        <button
          type="button"
          onClick={() => setTab('object')}
          className="py-2.5 flex items-center justify-center gap-1.5 border-b-2 cursor-pointer transition-colors"
          style={
            tab === 'object'
              ? { borderColor: 'var(--ne-accent)', color: 'var(--ne-accent)' }
              : { borderColor: 'transparent', color: 'var(--ne-graphite)' }
          }
          data-testid="scene3d-inspector-object-tab"
        >
          <Sliders className="w-3.5 h-3.5" />
          <span>Inspector</span>
        </button>
        <button
          type="button"
          onClick={() => setTab('lighting')}
          className="py-2.5 flex items-center justify-center gap-1.5 border-b-2 cursor-pointer transition-colors"
          style={
            tab === 'lighting'
              ? { borderColor: 'var(--ne-accent)', color: 'var(--ne-accent)' }
              : { borderColor: 'transparent', color: 'var(--ne-graphite)' }
          }
          data-testid="scene3d-inspector-lighting-tab"
        >
          <Sun className="w-3.5 h-3.5" />
          <span>Environment</span>
        </button>
      </div>

      <div className="flex-1 overflow-y-auto p-3.5 space-y-4">
        {tab === 'object' ? (
          selectedObject ? (
            <>
              {/* Object Identity & Geometry */}
              <div className="space-y-2.5">
                <div className="flex items-center justify-between gap-2">
                  <span
                    className="text-[11px] font-semibold uppercase tracking-wider"
                    style={{ color: 'var(--ne-graphite)' }}
                  >
                    Selected Mesh
                  </span>
                  <div className="flex items-center gap-1">
                    <button
                      type="button"
                      onClick={handleDropToFloor}
                      className="p-1.5 rounded border hover:opacity-80 cursor-pointer"
                      style={{ borderColor: 'var(--ne-rule-strong)' }}
                      title="Drop mesh flush to floor (Y = 0)"
                      aria-label="Drop to floor"
                    >
                      <ArrowDownToLine className="w-3.5 h-3.5" />
                    </button>
                    <button
                      type="button"
                      onClick={() => onDuplicateObject(selectedObject.id)}
                      className="p-1.5 rounded border hover:opacity-80 cursor-pointer"
                      style={{ borderColor: 'var(--ne-rule-strong)' }}
                      title="Duplicate mesh"
                      aria-label="Duplicate selected mesh"
                    >
                      <Copy className="w-3.5 h-3.5" />
                    </button>
                    <button
                      type="button"
                      onClick={() => onDeleteObject(selectedObject.id)}
                      className="p-1.5 rounded border hover:opacity-80 cursor-pointer"
                      style={{
                        borderColor: 'var(--ne-rule-strong)',
                        color: 'var(--ne-danger)',
                      }}
                      title="Delete mesh"
                      aria-label="Delete selected mesh"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
                  </div>
                </div>

                <label className="block space-y-1">
                  <span className="text-[11px]" style={{ color: 'var(--ne-graphite)' }}>
                    Name
                  </span>
                  <input
                    type="text"
                    value={selectedObject.name}
                    onChange={(e) =>
                      onUpdateObject(selectedObject.id, (obj) => ({
                        ...obj,
                        name: e.target.value,
                      }))
                    }
                    className="ne-input w-full"
                    data-testid="scene3d-inspector-name-input"
                  />
                </label>

                <label className="block space-y-1">
                  <span className="text-[11px]" style={{ color: 'var(--ne-graphite)' }}>
                    Parametric Geometry
                  </span>
                  <select
                    value={selectedObject.geometry}
                    onChange={(e) =>
                      onUpdateObject(selectedObject.id, (obj) => ({
                        ...obj,
                        geometry: e.target.value as GeometryKind,
                      }))
                    }
                    className="ne-input w-full"
                    data-testid="scene3d-inspector-geometry-select"
                  >
                    {GEOMETRY_KINDS.map((kind) => (
                      <option key={kind} value={kind}>
                        {GEOMETRY_LABELS[kind]}
                      </option>
                    ))}
                  </select>
                </label>
              </div>

              {/* Transform Section */}
              <div
                className="pt-3 border-t space-y-2.5"
                style={{ borderColor: 'var(--ne-rule)' }}
              >
                <div className="flex items-center justify-between">
                  <span
                    className="text-[11px] font-semibold uppercase tracking-wider"
                    style={{ color: 'var(--ne-graphite)' }}
                  >
                    Transform
                  </span>
                  <button
                    type="button"
                    onClick={() =>
                      onUpdateObject(selectedObject.id, (obj) => ({
                        ...obj,
                        transform: {
                          position: [0, GEOMETRY_HALF_EXTENTS[obj.geometry][1], 0],
                          rotation: [0, 0, 0],
                          scale: [1, 1, 1],
                        },
                      }))
                    }
                    className="text-[11px] inline-flex items-center gap-1 hover:underline cursor-pointer"
                    style={{ color: 'var(--ne-accent)' }}
                  >
                    <RotateCcw className="w-3 h-3" />
                    Reset
                  </button>
                </div>

                {(
                  [
                    { key: 'position', label: 'Position (m)', step: 0.1 },
                    { key: 'rotation', label: 'Rotation (°)', step: 5 },
                    { key: 'scale', label: 'Scale', step: 0.1 },
                  ] as const
                ).map(({ key, label, step }) => (
                  <div key={key} className="space-y-1">
                    <div className="text-[11px]" style={{ color: 'var(--ne-graphite)' }}>
                      {label}
                    </div>
                    <div className="grid grid-cols-3 gap-1.5">
                      {AXES.map((axis) => (
                        <label key={axis.label} className="relative block">
                          <span
                            className="absolute left-2 top-1/2 -translate-y-1/2 text-[10px] font-bold pointer-events-none"
                            style={{ color: axis.color }}
                          >
                            {axis.label}
                          </span>
                          <input
                            type="number"
                            step={step}
                            value={selectedObject.transform[key][axis.idx]}
                            onChange={(e) => updateVec(key, axis.idx, e.target.value)}
                            className="ne-input w-full pl-5 pr-1.5 ne-mono text-xs"
                            aria-label={`${label} ${axis.label}`}
                          />
                        </label>
                      ))}
                    </div>
                  </div>
                ))}
              </div>

              {/* PBR Material Section */}
              <div
                className="pt-3 border-t space-y-3"
                style={{ borderColor: 'var(--ne-rule)' }}
              >
                <div className="flex items-center gap-1.5">
                  <Palette className="w-3.5 h-3.5" style={{ color: 'var(--ne-accent)' }} />
                  <span
                    className="text-[11px] font-semibold uppercase tracking-wider"
                    style={{ color: 'var(--ne-graphite)' }}
                  >
                    PBR Material
                  </span>
                </div>

                {/* Base Color */}
                <div className="flex items-center justify-between gap-2">
                  <span className="text-xs">Base Color</span>
                  <div className="flex items-center gap-1.5">
                    <input
                      type="color"
                      value={selectedObject.material.color}
                      onChange={(e) =>
                        onUpdateObject(selectedObject.id, (obj) => ({
                          ...obj,
                          material: { ...obj.material, color: e.target.value },
                        }))
                      }
                      className="w-7 h-7 rounded border cursor-pointer bg-transparent"
                      style={{ borderColor: 'var(--ne-rule-strong)' }}
                      aria-label="Base color picker"
                    />
                    <input
                      type="text"
                      value={selectedObject.material.color}
                      onChange={(e) =>
                        onUpdateObject(selectedObject.id, (obj) => ({
                          ...obj,
                          material: { ...obj.material, color: e.target.value },
                        }))
                      }
                      className="ne-input w-22 ne-mono text-xs"
                      aria-label="Base color hex"
                    />
                  </div>
                </div>

                {/* Metalness */}
                <label className="block space-y-1">
                  <div className="flex justify-between text-xs">
                    <span>Metalness</span>
                    <span className="ne-mono" style={{ color: 'var(--ne-graphite)' }}>
                      {selectedObject.material.metalness.toFixed(2)}
                    </span>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={1}
                    step={0.02}
                    value={selectedObject.material.metalness}
                    onChange={(e) =>
                      onUpdateObject(selectedObject.id, (obj) => ({
                        ...obj,
                        material: {
                          ...obj.material,
                          metalness: Number(e.target.value),
                        },
                      }))
                    }
                    className="w-full ne-range"
                  />
                </label>

                {/* Roughness */}
                <label className="block space-y-1">
                  <div className="flex justify-between text-xs">
                    <span>Roughness</span>
                    <span className="ne-mono" style={{ color: 'var(--ne-graphite)' }}>
                      {selectedObject.material.roughness.toFixed(2)}
                    </span>
                  </div>
                  <input
                    type="range"
                    min={0.04}
                    max={1}
                    step={0.02}
                    value={selectedObject.material.roughness}
                    onChange={(e) =>
                      onUpdateObject(selectedObject.id, (obj) => ({
                        ...obj,
                        material: {
                          ...obj.material,
                          roughness: Number(e.target.value),
                        },
                      }))
                    }
                    className="w-full ne-range"
                  />
                </label>

                {/* Emissive */}
                <div className="space-y-1.5">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-xs">Emissive Glow</span>
                    <div className="flex items-center gap-1.5">
                      <input
                        type="color"
                        value={selectedObject.material.emissive}
                        onChange={(e) =>
                          onUpdateObject(selectedObject.id, (obj) => ({
                            ...obj,
                            material: { ...obj.material, emissive: e.target.value },
                          }))
                        }
                        className="w-7 h-7 rounded border cursor-pointer bg-transparent"
                        style={{ borderColor: 'var(--ne-rule-strong)' }}
                        aria-label="Emissive color picker"
                      />
                      <span className="ne-mono text-xs" style={{ color: 'var(--ne-graphite)' }}>
                        {selectedObject.material.emissiveIntensity.toFixed(2)}
                      </span>
                    </div>
                  </div>
                  <input
                    type="range"
                    min={0}
                    max={3}
                    step={0.05}
                    value={selectedObject.material.emissiveIntensity}
                    onChange={(e) =>
                      onUpdateObject(selectedObject.id, (obj) => ({
                        ...obj,
                        material: {
                          ...obj.material,
                          emissiveIntensity: Number(e.target.value),
                        },
                      }))
                    }
                    className="w-full ne-range"
                    aria-label="Emissive intensity"
                  />
                </div>

                {/* Opacity */}
                <label className="block space-y-1">
                  <div className="flex justify-between text-xs">
                    <span>Opacity</span>
                    <span className="ne-mono" style={{ color: 'var(--ne-graphite)' }}>
                      {selectedObject.material.opacity.toFixed(2)}
                    </span>
                  </div>
                  <input
                    type="range"
                    min={0.15}
                    max={1}
                    step={0.05}
                    value={selectedObject.material.opacity}
                    onChange={(e) =>
                      onUpdateObject(selectedObject.id, (obj) => ({
                        ...obj,
                        material: {
                          ...obj.material,
                          opacity: Number(e.target.value),
                        },
                      }))
                    }
                    className="w-full ne-range"
                  />
                </label>

                {/* Wireframe */}
                <label className="flex items-center justify-between text-xs pt-1 cursor-pointer">
                  <span>Mesh Wireframe</span>
                  <input
                    type="checkbox"
                    checked={selectedObject.material.wireframe}
                    onChange={(e) =>
                      onUpdateObject(selectedObject.id, (obj) => ({
                        ...obj,
                        material: { ...obj.material, wireframe: e.target.checked },
                      }))
                    }
                    className="w-4 h-4 accent-[var(--ne-accent)] cursor-pointer"
                  />
                </label>
              </div>
            </>
          ) : (
            <div
              className="p-5 text-center rounded-lg border border-dashed text-xs space-y-1.5"
              style={{
                borderColor: 'var(--ne-rule-strong)',
                color: 'var(--ne-graphite)',
              }}
            >
              <div className="font-semibold" style={{ color: 'var(--ne-ink)' }}>
                No Mesh Selected
              </div>
              <p>Click any object in the 3D viewport or Scene Graph to inspect transforms and PBR materials.</p>
            </div>
          )
        ) : (
          /* Environment & Lighting Tab */
          <div className="space-y-4">
            <label className="block space-y-1">
              <span
                className="text-[11px] font-semibold uppercase tracking-wider"
                style={{ color: 'var(--ne-graphite)' }}
              >
                Active Scene Name
              </span>
              <input
                type="text"
                value={project.name}
                onChange={(e) => onRenameProject(e.target.value)}
                className="ne-input w-full"
              />
            </label>

            <div className="space-y-2">
              <span
                className="text-[11px] font-semibold uppercase tracking-wider block"
                style={{ color: 'var(--ne-graphite)' }}
              >
                Environment Lighting Presets
              </span>
              <div className="space-y-1.5">
                {LIGHTING_PRESET_IDS.map((presetId) => {
                  const cfg = LIGHTING_PRESETS[presetId];
                  const active = project.lightingPreset === presetId;
                  return (
                    <button
                      key={presetId}
                      type="button"
                      onClick={() => onChangeLightingPreset(presetId)}
                      className="w-full text-left p-2.5 rounded-lg border transition-colors cursor-pointer space-y-1"
                      style={
                        active
                          ? {
                              backgroundColor: 'var(--ne-accent-soft)',
                              borderColor: 'var(--ne-accent)',
                            }
                          : {
                              backgroundColor: 'var(--ne-panel)',
                              borderColor: 'var(--ne-rule)',
                            }
                      }
                    >
                      <div className="flex items-center justify-between gap-2">
                        <span className="text-xs font-semibold">{cfg.label}</span>
                        <div className="flex items-center gap-1">
                          <span
                            className="w-3 h-3 rounded-full border border-black/20"
                            style={{ backgroundColor: cfg.background }}
                            title="Backdrop"
                          />
                          <span
                            className="w-3 h-3 rounded-full border border-black/20"
                            style={{ backgroundColor: cfg.keyColor }}
                            title="Key Light"
                          />
                          <span
                            className="w-3 h-3 rounded-full border border-black/20"
                            style={{ backgroundColor: cfg.rimColor }}
                            title="Rim Light"
                          />
                        </div>
                      </div>
                      <p className="text-[11px]" style={{ color: 'var(--ne-graphite)' }}>
                        {cfg.description}
                      </p>
                    </button>
                  );
                })}
              </div>
            </div>

            {/* 3-Point Rig Fine-Tuning */}
            <div
              className="pt-3 border-t space-y-3"
              style={{ borderColor: 'var(--ne-rule)' }}
            >
              <div className="flex items-center justify-between">
                <span
                  className="text-[11px] font-semibold uppercase tracking-wider"
                  style={{ color: 'var(--ne-graphite)' }}
                >
                  3-Point Rig Tuning
                </span>
                {project.customLighting ? (
                  <button
                    type="button"
                    onClick={() => onUpdateCustomLighting(undefined)}
                    className="text-[11px] hover:underline cursor-pointer"
                    style={{ color: 'var(--ne-accent)' }}
                  >
                    Reset overrides
                  </button>
                ) : null}
              </div>

              <div className="flex items-center justify-between text-xs">
                <span>Backdrop</span>
                <input
                  type="color"
                  value={effectiveLighting.background}
                  onChange={(e) =>
                    onUpdateCustomLighting({
                      ...project.customLighting,
                      background: e.target.value,
                    })
                  }
                  className="w-7 h-7 rounded border cursor-pointer bg-transparent"
                  style={{ borderColor: 'var(--ne-rule-strong)' }}
                />
              </div>

              <label className="block space-y-1">
                <div className="flex justify-between text-xs">
                  <span>Key Light Intensity</span>
                  <span className="ne-mono" style={{ color: 'var(--ne-graphite)' }}>
                    {effectiveLighting.keyIntensity.toFixed(2)}
                  </span>
                </div>
                <input
                  type="range"
                  min={0.2}
                  max={4}
                  step={0.1}
                  value={effectiveLighting.keyIntensity}
                  onChange={(e) =>
                    onUpdateCustomLighting({
                      ...project.customLighting,
                      keyIntensity: Number(e.target.value),
                    })
                  }
                  className="w-full ne-range"
                />
              </label>

              <label className="block space-y-1">
                <div className="flex justify-between text-xs">
                  <span>Rim Light Intensity</span>
                  <span className="ne-mono" style={{ color: 'var(--ne-graphite)' }}>
                    {effectiveLighting.rimIntensity.toFixed(2)}
                  </span>
                </div>
                <input
                  type="range"
                  min={0}
                  max={3.5}
                  step={0.1}
                  value={effectiveLighting.rimIntensity}
                  onChange={(e) =>
                    onUpdateCustomLighting({
                      ...project.customLighting,
                      rimIntensity: Number(e.target.value),
                    })
                  }
                  className="w-full ne-range"
                />
              </label>

              <label className="block space-y-1">
                <div className="flex justify-between text-xs">
                  <span>Ambient Fill</span>
                  <span className="ne-mono" style={{ color: 'var(--ne-graphite)' }}>
                    {effectiveLighting.ambientIntensity.toFixed(2)}
                  </span>
                </div>
                <input
                  type="range"
                  min={0.1}
                  max={2.2}
                  step={0.05}
                  value={effectiveLighting.ambientIntensity}
                  onChange={(e) =>
                    onUpdateCustomLighting({
                      ...project.customLighting,
                      ambientIntensity: Number(e.target.value),
                    })
                  }
                  className="w-full ne-range"
                />
              </label>
            </div>
          </div>
        )}
      </div>
    </aside>
  );
}
