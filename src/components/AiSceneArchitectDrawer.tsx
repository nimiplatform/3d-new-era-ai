import {
  AlertCircle,
  Check,
  Layers,
  Palette,
  Sparkles,
  Square,
  Wand2,
  X,
} from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import {
  SAMPLE_3D_PROMPTS,
  SAMPLE_ART_DIRECTIONS,
  SCENE_ARCHITECT_SLOT_ID,
  streamArtDirectionPalette,
  streamGenerate3dScene,
  type ArtDirectionPlan,
  type GeneratedScenePlan,
} from '../nimi/scene-architect-ai';
import { LIGHTING_PRESETS } from '../scene3d/presets';
import {
  GEOMETRY_LABELS,
  LIGHTING_PRESET_IDS,
  type LightingPresetId,
  type SceneProject,
} from '../scene3d/types';

export type AiArchitectTab = 'generate' | 'art-director';

interface AiSceneArchitectDrawerProps {
  readonly open: boolean;
  readonly activeProject: SceneProject;
  readonly onClose: () => void;
  readonly onLoadGeneratedScene: (
    plan: GeneratedScenePlan,
    mode: 'replace' | 'append',
  ) => void;
  readonly onApplyArtDirection: (plan: ArtDirectionPlan) => void;
}

export function AiSceneArchitectDrawer({
  open,
  activeProject,
  onClose,
  onLoadGeneratedScene,
  onApplyArtDirection,
}: AiSceneArchitectDrawerProps) {
  const [tab, setTab] = useState<AiArchitectTab>('generate');

  // Text -> 3D Scene state
  const [scenePrompt, setScenePrompt] = useState('');
  const [preferredPreset, setPreferredPreset] = useState<LightingPresetId | 'auto'>('auto');
  const [applyMode, setApplyMode] = useState<'replace' | 'append'>('replace');
  const [generatedPlan, setGeneratedPlan] = useState<GeneratedScenePlan | null>(null);

  // Lighting & Material Art Director state
  const [artPrompt, setArtPrompt] = useState('');
  const [artPlan, setArtPlan] = useState<ArtDirectionPlan | null>(null);

  // Shared streaming state
  const [streaming, setStreaming] = useState(false);
  const [streamPreview, setStreamPreview] = useState('');
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [appliedNotice, setAppliedNotice] = useState<string | null>(null);
  const abortRef = useRef<AbortController | null>(null);

  useEffect(() => {
    if (!open && abortRef.current) {
      abortRef.current.abort();
      abortRef.current = null;
      setStreaming(false);
    }
  }, [open]);

  if (!open) return null;

  const stopStreaming = () => {
    abortRef.current?.abort();
    abortRef.current = null;
    setStreaming(false);
  };

  const handleLoadSample = () => {
    setErrorMessage(null);
    setAppliedNotice(null);
    if (tab === 'generate') {
      const currentIdx = SAMPLE_3D_PROMPTS.indexOf(
        scenePrompt.trim() as (typeof SAMPLE_3D_PROMPTS)[number],
      );
      const next = SAMPLE_3D_PROMPTS[(currentIdx + 1) % SAMPLE_3D_PROMPTS.length]!;
      setScenePrompt(next);
    } else {
      const currentIdx = SAMPLE_ART_DIRECTIONS.indexOf(
        artPrompt.trim() as (typeof SAMPLE_ART_DIRECTIONS)[number],
      );
      const next =
        SAMPLE_ART_DIRECTIONS[(currentIdx + 1) % SAMPLE_ART_DIRECTIONS.length]!;
      setArtPrompt(next);
    }
  };

  const handleGenerateScene = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!scenePrompt.trim()) {
      setErrorMessage('Describe a 3D object, building, or diorama first.');
      return;
    }
    stopStreaming();

    const controller = new AbortController();
    abortRef.current = controller;
    setStreaming(true);
    setStreamPreview('');
    setErrorMessage(null);
    setAppliedNotice(null);
    setGeneratedPlan(null);

    const outcome = await streamGenerate3dScene({
      prompt: scenePrompt.trim(),
      preferredPreset: preferredPreset === 'auto' ? undefined : preferredPreset,
      signal: controller.signal,
      onDelta: (_delta, acc) => setStreamPreview(acc),
    });

    if (abortRef.current === controller) {
      abortRef.current = null;
      setStreaming(false);
    }

    if (outcome.status === 'completed') {
      setGeneratedPlan(outcome.plan);
    } else if (outcome.status === 'failed') {
      setErrorMessage(outcome.message);
    }
    // For 'connection-required' or 'cancelled', Nimi Center handles guidance silently.
  };

  const handleGenerateArtDirection = async (e: React.FormEvent) => {
    e.preventDefault();
    if (activeProject.objects.length === 0) {
      setErrorMessage('Add at least one mesh to your active scene before running Art Direction.');
      return;
    }
    stopStreaming();

    const controller = new AbortController();
    abortRef.current = controller;
    setStreaming(true);
    setStreamPreview('');
    setErrorMessage(null);
    setAppliedNotice(null);
    setArtPlan(null);

    const outcome = await streamArtDirectionPalette({
      project: activeProject,
      directionPrompt:
        artPrompt.trim() ||
        'Create a cohesive gallery PBR material palette and dramatic 3-point lighting setup.',
      signal: controller.signal,
      onDelta: (_delta, acc) => setStreamPreview(acc),
    });

    if (abortRef.current === controller) {
      abortRef.current = null;
      setStreaming(false);
    }

    if (outcome.status === 'completed') {
      setArtPlan(outcome.plan);
    } else if (outcome.status === 'failed') {
      setErrorMessage(outcome.message);
    }
  };

  const handleApplyScene = () => {
    if (!generatedPlan) return;
    onLoadGeneratedScene(generatedPlan, applyMode);
    setAppliedNotice(
      applyMode === 'replace'
        ? `Loaded "${generatedPlan.sceneName}" (${generatedPlan.objects.length} meshes) into 3D viewport.`
        : `Appended ${generatedPlan.objects.length} generated meshes into "${activeProject.name}".`,
    );
  };

  const handleApplyPalette = () => {
    if (!artPlan) return;
    onApplyArtDirection(artPlan);
    setAppliedNotice(
      `Applied "${artPlan.paletteName}" palette and ${LIGHTING_PRESETS[artPlan.lightingPreset].label} lighting.`,
    );
  };

  return (
    <div
      className="fixed inset-0 z-50 flex justify-end bg-black/40"
      role="dialog"
      aria-modal="true"
      aria-labelledby="scene3d-ai-title"
      data-testid="scene3d-ai-drawer"
    >
      <div
        className="w-full max-w-xl h-full flex flex-col shadow-2xl border-l ne-surface"
        style={{ borderColor: 'var(--ne-rule)' }}
      >
        {/* Header with on-demand <nimi-model-pill> */}
        <div
          className="px-5 py-4 border-b space-y-3"
          style={{ borderColor: 'var(--ne-rule)' }}
        >
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2 min-w-0">
              <Sparkles className="w-4 h-4 shrink-0" style={{ color: 'var(--ne-accent)' }} />
              <h2 id="scene3d-ai-title" className="text-base font-semibold truncate">
                AI 3D Scene Architect
              </h2>
            </div>
            <div className="flex items-center gap-2 shrink-0">
              <nimi-model-pill
                slot-id={SCENE_ARCHITECT_SLOT_ID}
                data-testid="scene3d-model-pill"
              ></nimi-model-pill>
              <button
                type="button"
                onClick={onClose}
                className="p-1.5 rounded-md hover:opacity-75 cursor-pointer"
                aria-label="Close AI 3D Scene Architect"
                data-testid="scene3d-ai-close-btn"
              >
                <X className="w-4 h-4" />
              </button>
            </div>
          </div>

          <p className="text-xs leading-relaxed" style={{ color: 'var(--ne-graphite)' }}>
            AI-assisted parametric geometry and look-development via your connected Nimi Runtime.
            Generated meshes remain fully editable in the viewport and exportable to GLB/OBJ.
          </p>

          {/* Feature Mode Tabs */}
          <div className="grid grid-cols-2 gap-1.5">
            <button
              type="button"
              onClick={() => {
                setTab('generate');
                setErrorMessage(null);
                setAppliedNotice(null);
              }}
              className="px-3 py-2 rounded-lg border text-xs font-semibold flex items-center justify-center gap-1.5 cursor-pointer transition-colors"
              style={
                tab === 'generate'
                  ? {
                      backgroundColor: 'var(--ne-accent-soft)',
                      borderColor: 'var(--ne-accent)',
                      color: 'var(--ne-accent)',
                    }
                  : {
                      backgroundColor: 'var(--ne-panel)',
                      borderColor: 'var(--ne-rule)',
                      color: 'var(--ne-ink-secondary)',
                    }
              }
              data-testid="scene3d-ai-tab-generate"
            >
              <Wand2 className="w-3.5 h-3.5" />
              <span>Text → 3D Scene</span>
            </button>
            <button
              type="button"
              onClick={() => {
                setTab('art-director');
                setErrorMessage(null);
                setAppliedNotice(null);
              }}
              className="px-3 py-2 rounded-lg border text-xs font-semibold flex items-center justify-center gap-1.5 cursor-pointer transition-colors"
              style={
                tab === 'art-director'
                  ? {
                      backgroundColor: 'var(--ne-accent-soft)',
                      borderColor: 'var(--ne-accent)',
                      color: 'var(--ne-accent)',
                    }
                  : {
                      backgroundColor: 'var(--ne-panel)',
                      borderColor: 'var(--ne-rule)',
                      color: 'var(--ne-ink-secondary)',
                    }
              }
              data-testid="scene3d-ai-tab-art"
            >
              <Palette className="w-3.5 h-3.5" />
              <span>Lighting &amp; Material Director</span>
            </button>
          </div>
        </div>

        {/* Drawer Body */}
        <div className="flex-1 overflow-y-auto p-5 space-y-4">
          {tab === 'generate' ? (
            <form onSubmit={handleGenerateScene} className="space-y-3.5">
              <div className="flex items-center justify-between gap-2">
                <label
                  htmlFor="scene3d-ai-prompt"
                  className="text-xs font-semibold"
                >
                  Describe your 3D scene or diorama
                </label>
                <button
                  type="button"
                  onClick={handleLoadSample}
                  className="text-xs font-medium hover:underline cursor-pointer"
                  style={{ color: 'var(--ne-accent)' }}
                  data-testid="scene3d-ai-sample-btn"
                >
                  Try sample prompt
                </button>
              </div>

              <textarea
                id="scene3d-ai-prompt"
                rows={4}
                value={scenePrompt}
                onChange={(e) => setScenePrompt(e.target.value)}
                placeholder="e.g. A glowing Japanese torii gate with stone lanterns on a mossy island"
                className="ne-input w-full resize-y leading-relaxed"
                data-testid="scene3d-ai-prompt-input"
              />

              <div className="flex flex-wrap items-center justify-between gap-2">
                <label className="flex items-center gap-2 text-xs">
                  <span style={{ color: 'var(--ne-graphite)' }}>Lighting mood:</span>
                  <select
                    value={preferredPreset}
                    onChange={(e) =>
                      setPreferredPreset(e.target.value as LightingPresetId | 'auto')
                    }
                    className="ne-input py-1 text-xs"
                  >
                    <option value="auto">Let AI choose</option>
                    {LIGHTING_PRESET_IDS.map((id) => (
                      <option key={id} value={id}>
                        {LIGHTING_PRESETS[id].label}
                      </option>
                    ))}
                  </select>
                </label>

                <div className="flex items-center gap-2">
                  {streaming ? (
                    <button
                      type="button"
                      onClick={stopStreaming}
                      className="ne-btn-secondary px-3 py-1.5 inline-flex items-center gap-1.5"
                    >
                      <Square className="w-3 h-3" />
                      <span>Stop</span>
                    </button>
                  ) : null}
                  <button
                    type="submit"
                    disabled={streaming}
                    className="ne-btn-primary px-4 py-1.5 inline-flex items-center gap-1.5"
                    data-testid="scene3d-ai-generate-btn"
                  >
                    <Sparkles className="w-3.5 h-3.5" />
                    <span>{streaming ? 'Generating 3D Scene…' : 'Generate 3D Scene'}</span>
                  </button>
                </div>
              </div>
            </form>
          ) : (
            <form onSubmit={handleGenerateArtDirection} className="space-y-3.5">
              <div
                className="p-3 rounded-lg border text-xs flex items-center justify-between gap-2 ne-panel"
                style={{ borderColor: 'var(--ne-rule)' }}
              >
                <div className="min-w-0">
                  <div className="font-semibold truncate">{activeProject.name}</div>
                  <div style={{ color: 'var(--ne-graphite)' }}>
                    {activeProject.objects.length} meshes · Current preset:{' '}
                    {LIGHTING_PRESETS[activeProject.lightingPreset].label}
                  </div>
                </div>
                <Layers className="w-4 h-4 shrink-0 opacity-60" />
              </div>

              <div className="flex items-center justify-between gap-2">
                <label htmlFor="scene3d-art-prompt" className="text-xs font-semibold">
                  Look-dev &amp; material direction
                </label>
                <button
                  type="button"
                  onClick={handleLoadSample}
                  className="text-xs font-medium hover:underline cursor-pointer"
                  style={{ color: 'var(--ne-accent)' }}
                  data-testid="scene3d-ai-sample-btn"
                >
                  Try sample brief
                </button>
              </div>

              <textarea
                id="scene3d-art-prompt"
                rows={3}
                value={artPrompt}
                onChange={(e) => setArtPrompt(e.target.value)}
                placeholder="e.g. Warm terracotta & brushed champagne brass gallery look with sunset rim light"
                className="ne-input w-full resize-y leading-relaxed"
                data-testid="scene3d-ai-prompt-input"
              />

              <div className="flex justify-end gap-2">
                {streaming ? (
                  <button
                    type="button"
                    onClick={stopStreaming}
                    className="ne-btn-secondary px-3 py-1.5 inline-flex items-center gap-1.5"
                  >
                    <Square className="w-3 h-3" />
                    <span>Stop</span>
                  </button>
                ) : null}
                <button
                  type="submit"
                  disabled={streaming}
                  className="ne-btn-primary px-4 py-1.5 inline-flex items-center gap-1.5"
                  data-testid="scene3d-ai-generate-btn"
                >
                  <Palette className="w-3.5 h-3.5" />
                  <span>{streaming ? 'Directing Lighting…' : 'Suggest Palette & Lighting'}</span>
                </button>
              </div>
            </form>
          )}

          {/* Error Notice */}
          {errorMessage ? (
            <div
              className="p-3 rounded-lg border text-xs flex items-start gap-2"
              style={{
                backgroundColor: 'var(--ne-danger-bg)',
                borderColor: 'var(--ne-danger)',
                color: 'var(--ne-danger)',
              }}
              role="alert"
              data-testid="scene3d-ai-error"
            >
              <AlertCircle className="w-4 h-4 shrink-0 mt-0.5" />
              <span>{errorMessage}</span>
            </div>
          ) : null}

          {/* Success Notice */}
          {appliedNotice ? (
            <div
              className="p-3 rounded-lg border text-xs flex items-center gap-2"
              style={{
                backgroundColor: 'var(--ne-ok-bg)',
                borderColor: 'var(--ne-ok)',
                color: 'var(--ne-ok)',
              }}
              role="status"
            >
              <Check className="w-4 h-4 shrink-0" />
              <span>{appliedNotice}</span>
            </div>
          ) : null}

          {/* Live Stream Preview */}
          {streaming && streamPreview ? (
            <div className="space-y-1">
              <div
                className="text-[11px] font-semibold uppercase tracking-wider"
                style={{ color: 'var(--ne-graphite)' }}
              >
                Streaming Parametric Blueprint…
              </div>
              <pre
                className="p-3 rounded-lg border text-[11px] max-h-40 overflow-y-auto whitespace-pre-wrap break-all ne-mono ne-panel"
                style={{ borderColor: 'var(--ne-rule)' }}
              >
                {streamPreview}
              </pre>
            </div>
          ) : null}

          {/* Parsed Text->3D Result Card */}
          {tab === 'generate' && generatedPlan ? (
            <div
              className="p-4 rounded-xl border space-y-3 ne-panel"
              style={{ borderColor: 'var(--ne-accent)' }}
              data-testid="scene3d-ai-generated-preview"
            >
              <div className="flex items-start justify-between gap-2">
                <div>
                  <h3 className="text-sm font-semibold">{generatedPlan.sceneName}</h3>
                  <p className="text-xs mt-0.5" style={{ color: 'var(--ne-graphite)' }}>
                    {generatedPlan.description}
                  </p>
                </div>
                <span
                  className="px-2 py-0.5 rounded-full text-[11px] font-semibold shrink-0 ne-mono"
                  style={{
                    backgroundColor: 'var(--ne-accent-soft)',
                    color: 'var(--ne-accent)',
                  }}
                >
                  {generatedPlan.objects.length} meshes
                </span>
              </div>

              <div className="text-xs" style={{ color: 'var(--ne-graphite)' }}>
                Lighting preset:{' '}
                <strong style={{ color: 'var(--ne-ink)' }}>
                  {LIGHTING_PRESETS[generatedPlan.lightingPreset].label}
                </strong>
              </div>

              <ul className="max-h-44 overflow-y-auto space-y-1 text-xs">
                {generatedPlan.objects.map((obj) => (
                  <li
                    key={obj.id}
                    className="flex items-center justify-between gap-2 px-2 py-1 rounded border ne-surface"
                    style={{ borderColor: 'var(--ne-rule)' }}
                  >
                    <div className="flex items-center gap-2 min-w-0">
                      <span
                        className="w-3 h-3 rounded-sm border border-black/20 shrink-0"
                        style={{ backgroundColor: obj.material.color }}
                      />
                      <span className="truncate font-medium">{obj.name}</span>
                    </div>
                    <span className="text-[11px] shrink-0" style={{ color: 'var(--ne-graphite)' }}>
                      {GEOMETRY_LABELS[obj.geometry]}
                    </span>
                  </li>
                ))}
              </ul>

              <div className="flex flex-wrap items-center justify-between gap-2 pt-2 border-t" style={{ borderColor: 'var(--ne-rule)' }}>
                <div className="inline-flex rounded-md border overflow-hidden text-xs" style={{ borderColor: 'var(--ne-rule-strong)' }}>
                  <button
                    type="button"
                    onClick={() => setApplyMode('replace')}
                    className="px-2.5 py-1 cursor-pointer"
                    style={
                      applyMode === 'replace'
                        ? {
                            backgroundColor: 'var(--ne-accent)',
                            color: 'var(--ne-accent-fg)',
                          }
                        : { color: 'var(--ne-ink-secondary)' }
                    }
                  >
                    Replace Scene
                  </button>
                  <button
                    type="button"
                    onClick={() => setApplyMode('append')}
                    className="px-2.5 py-1 cursor-pointer"
                    style={
                      applyMode === 'append'
                        ? {
                            backgroundColor: 'var(--ne-accent)',
                            color: 'var(--ne-accent-fg)',
                          }
                        : { color: 'var(--ne-ink-secondary)' }
                    }
                  >
                    Append Meshes
                  </button>
                </div>

                <button
                  type="button"
                  onClick={handleApplyScene}
                  className="ne-btn-primary px-4 py-1.5 inline-flex items-center gap-1.5"
                  data-testid="scene3d-ai-apply-btn"
                >
                  <Check className="w-3.5 h-3.5" />
                  <span>Load into 3D Viewport</span>
                </button>
              </div>
            </div>
          ) : null}

          {/* Parsed Art Direction Card */}
          {tab === 'art-director' && artPlan ? (
            <div
              className="p-4 rounded-xl border space-y-3 ne-panel"
              style={{ borderColor: 'var(--ne-accent)' }}
              data-testid="scene3d-ai-palette-preview"
            >
              <div>
                <h3 className="text-sm font-semibold">{artPlan.paletteName}</h3>
                <p className="text-xs mt-0.5" style={{ color: 'var(--ne-graphite)' }}>
                  {artPlan.rationale}
                </p>
              </div>

              <div className="text-xs flex flex-wrap items-center gap-2">
                <span style={{ color: 'var(--ne-graphite)' }}>Lighting preset:</span>
                <span
                  className="px-2 py-0.5 rounded-full font-medium"
                  style={{
                    backgroundColor: 'var(--ne-accent-soft)',
                    color: 'var(--ne-accent)',
                  }}
                >
                  {LIGHTING_PRESETS[artPlan.lightingPreset].label}
                </span>
              </div>

              <div className="flex flex-wrap gap-1.5">
                {artPlan.materialAssignments.slice(0, 10).map((mat, idx) => (
                  <div
                    key={`${mat.objectId ?? mat.objectName}_${idx}`}
                    className="inline-flex items-center gap-1.5 px-2 py-1 rounded border text-[11px] ne-surface"
                    style={{ borderColor: 'var(--ne-rule)' }}
                  >
                    <span
                      className="w-3 h-3 rounded-full border border-black/20"
                      style={{ backgroundColor: mat.color }}
                    />
                    <span className="max-w-28 truncate">{mat.objectName}</span>
                    <span className="ne-mono opacity-65">
                      M:{mat.metalness.toFixed(1)} R:{mat.roughness.toFixed(1)}
                    </span>
                  </div>
                ))}
              </div>

              <div className="flex justify-end pt-2 border-t" style={{ borderColor: 'var(--ne-rule)' }}>
                <button
                  type="button"
                  onClick={handleApplyPalette}
                  className="ne-btn-primary px-4 py-1.5 inline-flex items-center gap-1.5"
                  data-testid="scene3d-ai-apply-btn"
                >
                  <Check className="w-3.5 h-3.5" />
                  <span>Apply Palette</span>
                </button>
              </div>
            </div>
          ) : null}
        </div>
      </div>
    </div>
  );
}
