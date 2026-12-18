import {
  Box,
  Download,
  FileJson,
  Monitor,
  Moon,
  Sparkles,
  Sun,
} from 'lucide-react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { AiSceneArchitectDrawer } from './components/AiSceneArchitectDrawer';
import { BrandMark } from './components/BrandMark';
import { InspectorPanel } from './components/InspectorPanel';
import { JsonBackupModal } from './components/JsonBackupModal';
import { SceneGraphPanel } from './components/SceneGraphPanel';
import { Viewport3D } from './components/Viewport3D';
import {
  applyArtDirectionToProject,
  type ArtDirectionPlan,
  type GeneratedScenePlan,
} from './nimi/scene-architect-ai';
import { startPassiveNimiLifecycleObserver } from './nimi/runtime';
import { attachScene3dIntegrationProvider } from './nimi/scenes-provider';
import {
  exportSceneToGltf,
  exportSceneToObj,
  slugifyFilename,
  triggerBrowserDownload,
} from './scene3d/exporters';
import { createDefaultObject, duplicateSceneObject } from './scene3d/geometry';
import { createStarterProjects } from './scene3d/presets';
import { loadStudioState, saveStudioState } from './scene3d/storage';
import {
  createId,
  type GeometryKind,
  type LightingPresetId,
  type LightingTweaks,
  type SceneObject,
  type SceneProject,
  type StudioState,
  type ThemePreference,
} from './scene3d/types';

export function App() {
  const [state, setState] = useState<StudioState>(() => loadStudioState());
  const stateRef = useRef<StudioState>(state);
  stateRef.current = state;

  const activeProject = useMemo(
    () =>
      state.projects.find((p) => p.id === state.activeProjectId) ??
      state.projects[0]!,
    [state.projects, state.activeProjectId],
  );

  const [selectedObjectId, setSelectedObjectId] = useState<string | null>(
    () => activeProject.objects[0]?.id ?? null,
  );
  const [aiDrawerOpen, setAiDrawerOpen] = useState(false);
  const [jsonModalOpen, setJsonModalOpen] = useState(false);
  const [exportNotice, setExportNotice] = useState<string | null>(null);
  const [exportingGltf, setExportingGltf] = useState(false);

  // Persist local studio state in browser localStorage
  useEffect(() => {
    saveStudioState(state);
  }, [state]);

  // Apply surface theme preference cleanly (surface_tone: auto)
  useEffect(() => {
    const root = document.documentElement;
    if (state.theme === 'auto') {
      root.removeAttribute('data-theme');
    } else {
      root.setAttribute('data-theme', state.theme);
    }
  }, [state.theme]);

  // Keep selection valid whenever active project changes
  useEffect(() => {
    if (
      selectedObjectId &&
      !activeProject.objects.some((obj) => obj.id === selectedObjectId)
    ) {
      setSelectedObjectId(activeProject.objects[0]?.id ?? null);
    }
  }, [activeProject, selectedObjectId]);

  // Passive Nimi lifecycle observer & cross-app scenes.v1 integration provider.
  // NEVER clears the active 3D scene on transient disconnects
  // (`nimi:scope-change({ scope: null, retained: true })`) and NEVER opens Nimi Center on startup.
  useEffect(() => {
    const stopLifecycle = startPassiveNimiLifecycleObserver();
    const stopProvider = attachScene3dIntegrationProvider({
      readState: () => stateRef.current,
    });
    return () => {
      stopProvider();
      stopLifecycle();
    };
  }, []);

  const flashNotice = useCallback((message: string) => {
    setExportNotice(message);
  }, []);

  useEffect(() => {
    if (!exportNotice) return;
    const timer = window.setTimeout(() => setExportNotice(null), 3500);
    return () => window.clearTimeout(timer);
  }, [exportNotice]);

  const mutateActiveProject = useCallback(
    (updater: (proj: SceneProject) => SceneProject) => {
      const now = new Date().toISOString();
      setState((prev) => ({
        ...prev,
        projects: prev.projects.map((proj) =>
          proj.id === prev.activeProjectId
            ? { ...updater(proj), updatedAt: now }
            : proj,
        ),
      }));
    },
    [],
  );

  const handleAddObject = useCallback(
    (kind: GeometryKind) => {
      const created = createDefaultObject(kind, activeProject.objects.length);
      mutateActiveProject((proj) => ({
        ...proj,
        objects: [...proj.objects, created],
      }));
      setSelectedObjectId(created.id);
    },
    [activeProject.objects.length, mutateActiveProject],
  );

  const handleDuplicateObject = useCallback(
    (objectId: string) => {
      const source = activeProject.objects.find((o) => o.id === objectId);
      if (!source) return;
      const copy = duplicateSceneObject(source);
      mutateActiveProject((proj) => ({
        ...proj,
        objects: [...proj.objects, copy],
      }));
      setSelectedObjectId(copy.id);
    },
    [activeProject.objects, mutateActiveProject],
  );

  const handleToggleVisibility = useCallback(
    (objectId: string) => {
      mutateActiveProject((proj) => ({
        ...proj,
        objects: proj.objects.map((o) =>
          o.id === objectId ? { ...o, visible: !o.visible } : o,
        ),
      }));
    },
    [mutateActiveProject],
  );

  const handleDeleteObject = useCallback(
    (objectId: string) => {
      mutateActiveProject((proj) => ({
        ...proj,
        objects: proj.objects.filter((o) => o.id !== objectId),
      }));
      setSelectedObjectId((curr) => (curr === objectId ? null : curr));
    },
    [mutateActiveProject],
  );

  const handleUpdateObject = useCallback(
    (objectId: string, updater: (obj: SceneObject) => SceneObject) => {
      mutateActiveProject((proj) => ({
        ...proj,
        objects: proj.objects.map((o) => (o.id === objectId ? updater(o) : o)),
      }));
    },
    [mutateActiveProject],
  );

  const handleChangeLightingPreset = useCallback(
    (preset: LightingPresetId) => {
      mutateActiveProject((proj) => ({
        ...proj,
        lightingPreset: preset,
        customLighting: undefined,
      }));
    },
    [mutateActiveProject],
  );

  const handleUpdateCustomLighting = useCallback(
    (tweaks: LightingTweaks | undefined) => {
      mutateActiveProject((proj) => ({
        ...proj,
        customLighting: tweaks,
      }));
    },
    [mutateActiveProject],
  );

  const handleRenameProject = useCallback(
    (name: string) => {
      mutateActiveProject((proj) => ({
        ...proj,
        name,
      }));
    },
    [mutateActiveProject],
  );

  const handleSelectProject = useCallback((projectId: string) => {
    setState((prev) => ({
      ...prev,
      activeProjectId: projectId,
    }));
    const target = stateRef.current.projects.find((p) => p.id === projectId);
    setSelectedObjectId(target?.objects[0]?.id ?? null);
  }, []);

  const handleCreateProject = useCallback(() => {
    const now = new Date().toISOString();
    const firstBox = createDefaultObject('pedestal', 0);
    const created: SceneProject = {
      id: createId('proj'),
      name: `Untitled Studio ${stateRef.current.projects.length + 1}`,
      description: 'New parametric 3D scene workspace.',
      lightingPreset: 'studio-day',
      objects: [firstBox],
      createdAt: now,
      updatedAt: now,
    };
    setState((prev) => ({
      ...prev,
      activeProjectId: created.id,
      projects: [created, ...prev.projects],
    }));
    setSelectedObjectId(firstBox.id);
  }, []);

  const handleDuplicateProject = useCallback(() => {
    const now = new Date().toISOString();
    const copy: SceneProject = {
      ...activeProject,
      id: createId('proj'),
      name: `${activeProject.name} Copy`,
      objects: activeProject.objects.map((o) => ({
        ...o,
        id: createId(o.geometry),
        transform: {
          position: [...o.transform.position] as [number, number, number],
          rotation: [...o.transform.rotation] as [number, number, number],
          scale: [...o.transform.scale] as [number, number, number],
        },
        material: { ...o.material },
      })),
      createdAt: now,
      updatedAt: now,
    };
    setState((prev) => ({
      ...prev,
      activeProjectId: copy.id,
      projects: [copy, ...prev.projects],
    }));
    setSelectedObjectId(copy.objects[0]?.id ?? null);
  }, [activeProject]);

  const handleDeleteProject = useCallback((projectId: string) => {
    setState((prev) => {
      if (prev.projects.length <= 1) return prev;
      const remaining = prev.projects.filter((p) => p.id !== projectId);
      const nextActive =
        prev.activeProjectId === projectId
          ? remaining[0]!.id
          : prev.activeProjectId;
      return {
        ...prev,
        activeProjectId: nextActive,
        projects: remaining,
      };
    });
  }, []);

  const handleResetStarters = useCallback(() => {
    const starters = createStarterProjects(new Date().toISOString());
    setState((prev) => ({
      ...prev,
      activeProjectId: starters[0]!.id,
      projects: starters,
    }));
    setSelectedObjectId(starters[0]!.objects[0]?.id ?? null);
    flashNotice('Restored 3 starter showcase scenes.');
  }, [flashNotice]);

  const handleImportProject = useCallback(
    (imported: SceneProject) => {
      const uniqueProject: SceneProject = {
        ...imported,
        id: createId('proj'),
      };
      setState((prev) => ({
        ...prev,
        activeProjectId: uniqueProject.id,
        projects: [uniqueProject, ...prev.projects],
      }));
      setSelectedObjectId(uniqueProject.objects[0]?.id ?? null);
      flashNotice(`Imported "${uniqueProject.name}" (${uniqueProject.objects.length} meshes).`);
    },
    [flashNotice],
  );

  const handleExportObj = useCallback(() => {
    const objText = exportSceneToObj(activeProject);
    const filename = `${slugifyFilename(activeProject.name)}.obj`;
    triggerBrowserDownload(objText, filename, 'text/plain;charset=utf-8');
    flashNotice(`Exported ${filename}`);
  }, [activeProject, flashNotice]);

  const handleExportGltf = useCallback(async () => {
    setExportingGltf(true);
    try {
      const glbBuffer = await exportSceneToGltf(activeProject, { binary: true });
      const filename = `${slugifyFilename(activeProject.name)}.glb`;
      triggerBrowserDownload(glbBuffer, filename, 'model/gltf-binary');
      flashNotice(`Exported ${filename}`);
    } catch {
      // Fallback to pretty .gltf JSON if binary arraybuffer fails in constrained environment
      const gltfJson = await exportSceneToGltf(activeProject, { binary: false });
      const filename = `${slugifyFilename(activeProject.name)}.gltf`;
      triggerBrowserDownload(gltfJson, filename, 'model/gltf+json;charset=utf-8');
      flashNotice(`Exported ${filename}`);
    } finally {
      setExportingGltf(false);
    }
  }, [activeProject, flashNotice]);

  const handleLoadGeneratedScene = useCallback(
    (plan: GeneratedScenePlan, mode: 'replace' | 'append') => {
      if (mode === 'replace') {
        mutateActiveProject((proj) => ({
          ...proj,
          name: plan.sceneName,
          description: plan.description,
          lightingPreset: plan.lightingPreset,
          customLighting: undefined,
          objects: [...plan.objects],
        }));
      } else {
        mutateActiveProject((proj) => ({
          ...proj,
          objects: [...proj.objects, ...plan.objects],
        }));
      }
      setSelectedObjectId(plan.objects[0]?.id ?? null);
      flashNotice(
        mode === 'replace'
          ? `Loaded AI scene "${plan.sceneName}"`
          : `Appended ${plan.objects.length} AI meshes`,
      );
    },
    [flashNotice, mutateActiveProject],
  );

  const handleApplyArtDirection = useCallback(
    (plan: ArtDirectionPlan) => {
      mutateActiveProject((proj) => applyArtDirectionToProject(proj, plan));
      flashNotice(`Applied "${plan.paletteName}" lighting & PBR palette`);
    },
    [flashNotice, mutateActiveProject],
  );

  const cycleTheme = useCallback(() => {
    const order: ThemePreference[] = ['auto', 'light', 'dark'];
    setState((prev) => ({
      ...prev,
      theme: order[(order.indexOf(prev.theme) + 1) % order.length]!,
    }));
  }, []);

  const selectedObject =
    (selectedObjectId
      ? activeProject.objects.find((o) => o.id === selectedObjectId)
      : null) ?? null;

  return (
    <div className="h-full flex flex-col overflow-hidden">
      {/* Studio Top Bar — Zero Nimi status bars or badges */}
      <header
        className="h-13 shrink-0 px-3 sm:px-4 border-b flex items-center justify-between gap-2 ne-surface"
        style={{ borderColor: 'var(--ne-rule)' }}
      >
        <div className="flex items-center gap-2.5 min-w-0">
          <BrandMark size={28} />
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <h1 className="text-sm font-bold tracking-tight truncate">
                3D New Era AI
              </h1>
              <span
                className="hidden md:inline-block text-[11px] px-1.5 py-0.5 rounded border ne-mono"
                style={{
                  borderColor: 'var(--ne-rule-strong)',
                  color: 'var(--ne-graphite)',
                }}
              >
                3D Studio
              </span>
            </div>
            <div
              className="text-[11px] truncate max-w-44 sm:max-w-72"
              style={{ color: 'var(--ne-graphite)' }}
              data-testid="scene3d-active-project-name"
            >
              {activeProject.name}
            </div>
          </div>
        </div>

        {/* Center/Right Studio Actions */}
        <div className="flex items-center gap-1.5 sm:gap-2 shrink-0">
          {exportNotice ? (
            <span
              className="hidden xl:inline-flex items-center px-2.5 py-1 rounded-md text-xs font-medium"
              style={{
                backgroundColor: 'var(--ne-ok-bg)',
                color: 'var(--ne-ok)',
              }}
              role="status"
              data-testid="scene3d-export-notice"
            >
              {exportNotice}
            </span>
          ) : null}

          <button
            type="button"
            onClick={handleExportGltf}
            disabled={exportingGltf}
            className="ne-btn-secondary px-2.5 py-1.5 inline-flex items-center gap-1.5 text-xs"
            data-testid="scene3d-export-gltf-btn"
            title="Export active 3D scene to binary GLB / GLTF"
          >
            <Box className="w-3.5 h-3.5" />
            <span className="hidden sm:inline">
              {exportingGltf ? 'Exporting…' : 'Export GLB'}
            </span>
          </button>

          <button
            type="button"
            onClick={handleExportObj}
            className="ne-btn-secondary px-2.5 py-1.5 inline-flex items-center gap-1.5 text-xs"
            data-testid="scene3d-export-obj-btn"
            title="Export active 3D scene to Wavefront OBJ"
          >
            <Download className="w-3.5 h-3.5" />
            <span className="hidden sm:inline">Export OBJ</span>
          </button>

          <button
            type="button"
            onClick={() => setJsonModalOpen(true)}
            className="ne-btn-secondary px-2.5 py-1.5 inline-flex items-center gap-1.5 text-xs"
            data-testid="scene3d-json-backup-btn"
            title="JSON Scene Backup & Import"
          >
            <FileJson className="w-3.5 h-3.5" />
            <span className="hidden lg:inline">JSON</span>
          </button>

          <button
            type="button"
            onClick={() => setAiDrawerOpen(true)}
            className="ne-btn-primary px-3 py-1.5 inline-flex items-center gap-1.5 text-xs"
            data-testid="scene3d-open-ai-btn"
          >
            <Sparkles className="w-3.5 h-3.5" />
            <span>AI Scene Architect</span>
          </button>

          <button
            type="button"
            onClick={cycleTheme}
            className="ne-btn-secondary p-1.5"
            aria-label={`Surface theme: ${state.theme}. Click to cycle theme.`}
            title={`Theme: ${state.theme}`}
            data-testid="scene3d-theme-toggle"
          >
            {state.theme === 'dark' ? (
              <Moon className="w-3.5 h-3.5" />
            ) : state.theme === 'light' ? (
              <Sun className="w-3.5 h-3.5" />
            ) : (
              <Monitor className="w-3.5 h-3.5" />
            )}
          </button>
        </div>
      </header>

      {/* Main 3-Pane Studio Workspace */}
      <main className="flex-1 min-h-0 flex overflow-hidden">
        <SceneGraphPanel
          projects={state.projects}
          activeProject={activeProject}
          selectedObjectId={selectedObjectId}
          onSelectObject={setSelectedObjectId}
          onAddObject={handleAddObject}
          onDuplicateObject={handleDuplicateObject}
          onToggleVisibility={handleToggleVisibility}
          onDeleteObject={handleDeleteObject}
          onSelectProject={handleSelectProject}
          onCreateProject={handleCreateProject}
          onDuplicateProject={handleDuplicateProject}
          onDeleteProject={handleDeleteProject}
          onResetStarters={handleResetStarters}
        />

        <Viewport3D
          project={activeProject}
          selectedObjectId={selectedObjectId}
          onSelectObject={setSelectedObjectId}
          onChangeLightingPreset={handleChangeLightingPreset}
        />

        <InspectorPanel
          project={activeProject}
          selectedObject={selectedObject}
          onUpdateObject={handleUpdateObject}
          onDuplicateObject={handleDuplicateObject}
          onDeleteObject={handleDeleteObject}
          onRenameProject={handleRenameProject}
          onChangeLightingPreset={handleChangeLightingPreset}
          onUpdateCustomLighting={handleUpdateCustomLighting}
        />
      </main>

      {/* On-Demand AI 3D Scene Architect Drawer (<nimi-model-pill> mounted ONLY here) */}
      <AiSceneArchitectDrawer
        open={aiDrawerOpen}
        activeProject={activeProject}
        onClose={() => setAiDrawerOpen(false)}
        onLoadGeneratedScene={handleLoadGeneratedScene}
        onApplyArtDirection={handleApplyArtDirection}
      />

      {/* Portable JSON Backup / Import Modal */}
      <JsonBackupModal
        open={jsonModalOpen}
        project={activeProject}
        onClose={() => setJsonModalOpen(false)}
        onImportProject={handleImportProject}
      />
    </div>
  );
}

export default App;
