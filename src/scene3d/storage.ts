import { normalizeSceneObject } from './geometry';
import { createStarterProjects } from './presets';
import {
  LIGHTING_PRESET_IDS,
  type LightingPresetId,
  type SceneProject,
  type StudioState,
  type ThemePreference,
} from './types';

export const SCENE3D_STORAGE_KEY = 'newera3d.studio.v1';

export function createInitialStudioState(): StudioState {
  const projects = createStarterProjects();
  return {
    version: 1,
    activeProjectId: projects[0]!.id,
    projects,
    theme: 'auto',
  };
}

function normalizeProject(raw: unknown, idx: number): SceneProject | null {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return null;
  const rec = raw as Record<string, unknown>;
  if (typeof rec.id !== 'string' || !rec.id.trim()) return null;
  if (!Array.isArray(rec.objects)) return null;

  const presetRaw = typeof rec.lightingPreset === 'string' ? rec.lightingPreset : '';
  const lightingPreset: LightingPresetId = (
    LIGHTING_PRESET_IDS as readonly string[]
  ).includes(presetRaw)
    ? (presetRaw as LightingPresetId)
    : 'studio-day';

  const objects = rec.objects
    .filter((item): item is Record<string, unknown> => Boolean(item && typeof item === 'object' && !Array.isArray(item)))
    .slice(0, 64)
    .map((item, i) => normalizeSceneObject(item, i));

  const now = new Date().toISOString();
  return {
    id: rec.id.trim(),
    name:
      typeof rec.name === 'string' && rec.name.trim()
        ? rec.name.trim().slice(0, 80)
        : `Scene ${idx + 1}`,
    description: typeof rec.description === 'string' ? rec.description.slice(0, 240) : '',
    lightingPreset,
    ...(rec.customLighting && typeof rec.customLighting === 'object' && !Array.isArray(rec.customLighting)
      ? { customLighting: rec.customLighting as SceneProject['customLighting'] }
      : {}),
    objects,
    createdAt: typeof rec.createdAt === 'string' && rec.createdAt ? rec.createdAt : now,
    updatedAt: typeof rec.updatedAt === 'string' && rec.updatedAt ? rec.updatedAt : now,
  };
}

export function loadStudioState(): StudioState {
  if (typeof window === 'undefined' || !window.localStorage) {
    return createInitialStudioState();
  }
  try {
    const raw = window.localStorage.getItem(SCENE3D_STORAGE_KEY);
    if (!raw) return createInitialStudioState();
    const parsed = JSON.parse(raw) as unknown;
    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
      return createInitialStudioState();
    }
    const rec = parsed as Record<string, unknown>;
    const rawProjects = Array.isArray(rec.projects) ? rec.projects : [];
    const projects = rawProjects
      .map((item, idx) => normalizeProject(item, idx))
      .filter((p): p is SceneProject => p !== null);

    if (projects.length === 0) {
      return createInitialStudioState();
    }

    const activeProjectId =
      typeof rec.activeProjectId === 'string' &&
      projects.some((p) => p.id === rec.activeProjectId)
        ? rec.activeProjectId
        : projects[0]!.id;

    const theme: ThemePreference =
      rec.theme === 'light' || rec.theme === 'dark' || rec.theme === 'auto'
        ? rec.theme
        : 'auto';

    return {
      version: 1,
      activeProjectId,
      projects,
      theme,
    };
  } catch {
    return createInitialStudioState();
  }
}

export function saveStudioState(state: StudioState): void {
  if (typeof window === 'undefined' || !window.localStorage) return;
  try {
    window.localStorage.setItem(SCENE3D_STORAGE_KEY, JSON.stringify(state));
  } catch {
    // Ignore storage quota or private-mode exceptions gracefully.
  }
}
