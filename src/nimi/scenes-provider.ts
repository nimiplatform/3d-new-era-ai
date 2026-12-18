import {
  getNimiShell,
  waitForNimiShell,
  type NimiAppScope,
  type NimiShellElement,
} from '@nimiplatform/app-shell';
import type {
  NimiAppIntegrationProvider,
  NimiIntegrationProviderOperation,
} from '@nimiplatform/sdk/app';
import { computeSceneBounds, estimateSceneTriangles } from '../scene3d/geometry';
import { loadStudioState } from '../scene3d/storage';
import type {
  GeometryKind,
  LightingPresetId,
  SceneBounds,
  StudioState,
} from '../scene3d/types';

export const SCENE3D_INTEGRATION_ID =
  'io.github.nimiplatform.3d-new-era-ai.scenes.v1';
export const SCENE3D_DISPLAY_NAME = '3D New Era AI · 3D Scene Studio';
export const SCENES_LIST_PROJECTS_OP = 'scenes.list_projects';
export const SCENES_GET_SUMMARY_OP = 'scenes.get_summary';

export interface SceneProjectCatalogEntry {
  readonly id: string;
  readonly name: string;
  readonly description: string;
  readonly lightingPreset: LightingPresetId;
  readonly objectCount: number;
  readonly visibleObjectCount: number;
  readonly estimatedTriangles: number;
  readonly isActive: boolean;
  readonly updatedAt: string;
}

export interface ListSceneProjectsOutput {
  readonly generatedAt: string;
  readonly activeProjectId: string;
  readonly totalProjects: number;
  readonly totalObjects: number;
  readonly projects: readonly SceneProjectCatalogEntry[];
}

export interface SceneSummaryObjectEntry {
  readonly id: string;
  readonly name: string;
  readonly geometry: GeometryKind;
  readonly visible: boolean;
  readonly position: readonly [number, number, number];
  readonly scale: readonly [number, number, number];
  readonly color: string;
  readonly metalness: number;
  readonly roughness: number;
  readonly wireframe: boolean;
}

export interface SceneProjectSummaryOutput {
  readonly generatedAt: string;
  readonly project: {
    readonly id: string;
    readonly name: string;
    readonly description: string;
    readonly lightingPreset: LightingPresetId;
    readonly objectCount: number;
    readonly visibleObjectCount: number;
    readonly estimatedTriangles: number;
    readonly updatedAt: string;
  };
  readonly bounds: SceneBounds;
  readonly geometryHistogram: Readonly<Record<string, number>>;
  readonly objects: readonly SceneSummaryObjectEntry[];
}

const LIST_PROJECTS_INPUT_SCHEMA = JSON.stringify({
  type: 'object',
  additionalProperties: false,
  properties: {
    limit: {
      type: 'integer',
      minimum: 1,
      maximum: 50,
    },
  },
});

const LIST_PROJECTS_OUTPUT_SCHEMA = JSON.stringify({
  type: 'object',
  additionalProperties: false,
  properties: {
    generatedAt: { type: 'string' },
    activeProjectId: { type: 'string' },
    totalProjects: { type: 'integer' },
    totalObjects: { type: 'integer' },
    projects: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          id: { type: 'string' },
          name: { type: 'string' },
          description: { type: 'string' },
          lightingPreset: { type: 'string' },
          objectCount: { type: 'integer' },
          visibleObjectCount: { type: 'integer' },
          estimatedTriangles: { type: 'integer' },
          isActive: { type: 'boolean' },
          updatedAt: { type: 'string' },
        },
        required: [
          'id',
          'name',
          'description',
          'lightingPreset',
          'objectCount',
          'visibleObjectCount',
          'estimatedTriangles',
          'isActive',
          'updatedAt',
        ],
      },
    },
  },
  required: ['generatedAt', 'activeProjectId', 'totalProjects', 'totalObjects', 'projects'],
});

const GET_SUMMARY_INPUT_SCHEMA = JSON.stringify({
  type: 'object',
  additionalProperties: false,
  properties: {
    projectId: {
      type: 'string',
    },
  },
});

const GET_SUMMARY_OUTPUT_SCHEMA = JSON.stringify({
  type: 'object',
  additionalProperties: false,
  properties: {
    generatedAt: { type: 'string' },
    project: {
      type: 'object',
      properties: {
        id: { type: 'string' },
        name: { type: 'string' },
        description: { type: 'string' },
        lightingPreset: { type: 'string' },
        objectCount: { type: 'integer' },
        visibleObjectCount: { type: 'integer' },
        estimatedTriangles: { type: 'integer' },
        updatedAt: { type: 'string' },
      },
      required: [
        'id',
        'name',
        'description',
        'lightingPreset',
        'objectCount',
        'visibleObjectCount',
        'estimatedTriangles',
        'updatedAt',
      ],
    },
    bounds: {
      type: 'object',
      properties: {
        min: { type: 'array', items: { type: 'number' } },
        max: { type: 'array', items: { type: 'number' } },
        center: { type: 'array', items: { type: 'number' } },
        size: { type: 'array', items: { type: 'number' } },
        radius: { type: 'number' },
      },
      required: ['min', 'max', 'center', 'size', 'radius'],
    },
    geometryHistogram: { type: 'object' },
    objects: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          id: { type: 'string' },
          name: { type: 'string' },
          geometry: { type: 'string' },
          visible: { type: 'boolean' },
          position: { type: 'array', items: { type: 'number' } },
          scale: { type: 'array', items: { type: 'number' } },
          color: { type: 'string' },
          metalness: { type: 'number' },
          roughness: { type: 'number' },
          wireframe: { type: 'boolean' },
        },
        required: [
          'id',
          'name',
          'geometry',
          'visible',
          'position',
          'scale',
          'color',
          'metalness',
          'roughness',
          'wireframe',
        ],
      },
    },
  },
  required: ['generatedAt', 'project', 'bounds', 'geometryHistogram', 'objects'],
});

export const SCENE3D_INTEGRATION_OPERATIONS: readonly NimiIntegrationProviderOperation[] =
  Object.freeze([
    {
      name: SCENES_LIST_PROJECTS_OP,
      displayName: 'List local 3D scene projects',
      description:
        'List saved 3D scene projects in 3D New Era AI with lighting presets, object counts, and estimated triangle budgets.',
      inputSchemaJson: LIST_PROJECTS_INPUT_SCHEMA,
      outputSchemaJson: LIST_PROJECTS_OUTPUT_SCHEMA,
      effect: 'read',
      supportsCancel: false,
      retryPolicy: 'none',
    },
    {
      name: SCENES_GET_SUMMARY_OP,
      displayName: 'Get 3D scene geometry & material summary',
      description:
        'Read bounding box dimensions, geometry histogram, lighting preset, and mesh summaries for a specific or active 3D scene.',
      inputSchemaJson: GET_SUMMARY_INPUT_SCHEMA,
      outputSchemaJson: GET_SUMMARY_OUTPUT_SCHEMA,
      effect: 'read',
      supportsCancel: false,
      retryPolicy: 'none',
    },
  ]);

export function selectSceneProjectsCatalog(
  state: StudioState,
  input: { readonly limit?: number } = {},
  nowIso = new Date().toISOString(),
): ListSceneProjectsOutput {
  const rawLimit =
    typeof input.limit === 'number' && Number.isFinite(input.limit)
      ? Math.trunc(input.limit)
      : 25;
  const limit = Math.max(1, Math.min(50, rawLimit));

  const projects: SceneProjectCatalogEntry[] = state.projects.slice(0, limit).map((proj) => ({
    id: proj.id,
    name: proj.name,
    description: proj.description,
    lightingPreset: proj.lightingPreset,
    objectCount: proj.objects.length,
    visibleObjectCount: proj.objects.filter((o) => o.visible).length,
    estimatedTriangles: estimateSceneTriangles(proj.objects),
    isActive: proj.id === state.activeProjectId,
    updatedAt: proj.updatedAt,
  }));

  const totalObjects = state.projects.reduce((acc, p) => acc + p.objects.length, 0);

  return {
    generatedAt: nowIso,
    activeProjectId: state.activeProjectId,
    totalProjects: state.projects.length,
    totalObjects,
    projects,
  };
}

export function selectSceneProjectSummary(
  state: StudioState,
  input: { readonly projectId?: string } = {},
  nowIso = new Date().toISOString(),
): SceneProjectSummaryOutput {
  const targetId =
    typeof input.projectId === 'string' && input.projectId.trim()
      ? input.projectId.trim()
      : state.activeProjectId;

  const project = state.projects.find((p) => p.id === targetId);
  if (!project) {
    throw new Error('SCENE3D_PROJECT_NOT_FOUND');
  }

  const histogram: Record<string, number> = {};
  for (const obj of project.objects) {
    histogram[obj.geometry] = (histogram[obj.geometry] ?? 0) + 1;
  }

  return {
    generatedAt: nowIso,
    project: {
      id: project.id,
      name: project.name,
      description: project.description,
      lightingPreset: project.lightingPreset,
      objectCount: project.objects.length,
      visibleObjectCount: project.objects.filter((o) => o.visible).length,
      estimatedTriangles: estimateSceneTriangles(project.objects),
      updatedAt: project.updatedAt,
    },
    bounds: computeSceneBounds(project.objects),
    geometryHistogram: histogram,
    objects: project.objects.map((obj) => ({
      id: obj.id,
      name: obj.name,
      geometry: obj.geometry,
      visible: obj.visible,
      position: [...obj.transform.position] as [number, number, number],
      scale: [...obj.transform.scale] as [number, number, number],
      color: obj.material.color,
      metalness: obj.material.metalness,
      roughness: obj.material.roughness,
      wireframe: obj.material.wireframe,
    })),
  };
}

export function dispatchScene3dIntegrationOperation(
  readState: () => StudioState,
  operation: string,
  inputJson: string,
  nowIso = new Date().toISOString(),
): unknown {
  let parsed: unknown = {};
  if (inputJson && inputJson.trim().length > 0) {
    try {
      parsed = JSON.parse(inputJson) as unknown;
    } catch {
      throw new Error('SCENE3D_INVALID_INPUT');
    }
  }
  if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
    throw new Error('SCENE3D_INVALID_INPUT');
  }
  const obj = parsed as Record<string, unknown>;

  if (operation === SCENES_LIST_PROJECTS_OP) {
    const limit = typeof obj.limit === 'number' ? obj.limit : undefined;
    return selectSceneProjectsCatalog(readState(), { limit }, nowIso);
  }

  if (operation === SCENES_GET_SUMMARY_OP) {
    const projectId = typeof obj.projectId === 'string' ? obj.projectId : undefined;
    return selectSceneProjectSummary(readState(), { projectId }, nowIso);
  }

  throw new Error('SCENE3D_UNSUPPORTED_OPERATION');
}

export async function serveScene3dIntegrationScope(
  provider: NimiAppIntegrationProvider,
  readState: () => StudioState,
  signal: AbortSignal,
  options: { readonly nowIso?: () => string } = {},
): Promise<void> {
  const target = await provider.registerProvider({
    integrationId: SCENE3D_INTEGRATION_ID,
    displayName: SCENE3D_DISPLAY_NAME,
    skill:
      'Inspect local parametric 3D scene projects, geometry histograms, bounds, and PBR material summaries in 3D New Era AI.',
    operations: [...SCENE3D_INTEGRATION_OPERATIONS],
  });

  try {
    while (!signal.aborted) {
      let batch;
      try {
        batch = await provider.pollProvider({ waitMs: 25000 });
      } catch {
        if (signal.aborted) break;
        await new Promise((resolve) => setTimeout(resolve, 1500));
        continue;
      }

      for (const call of batch.calls) {
        if (signal.aborted) return;
        let resultJson = '';
        let errorCode = '';
        try {
          if (call.targetRef !== target.targetRef) {
            throw new Error('SCENE3D_TARGET_MISMATCH');
          }
          const payload = dispatchScene3dIntegrationOperation(
            readState,
            call.operation,
            call.inputJson,
            options.nowIso?.() ?? new Date().toISOString(),
          );
          resultJson = JSON.stringify(payload);
        } catch (cause) {
          resultJson = '';
          errorCode =
            cause instanceof Error && /^SCENE3D_[A-Z0-9_]+$/.test(cause.message)
              ? cause.message
              : 'SCENE3D_OPERATION_FAILED';
        }
        if (!signal.aborted) {
          await provider
            .completeProvider({
              callId: call.callId,
              resultJson,
              errorCode,
            })
            .catch(() => undefined);
        }
      }
    }
  } finally {
    await provider
      .unregisterProvider({ targetRef: target.targetRef })
      .catch(() => undefined);
  }
}

/**
 * Passively attaches to `<nimi-shell>` and registers
 * `io.github.nimiplatform.3d-new-era-ai.scenes.v1` via direct `scope.client.integration`
 * whenever a connected Runtime scope is active. Unregisters cleanly on disconnect/revoke,
 * renders zero intrusive UI, and never opens Nimi Center automatically.
 */
export function attachScene3dIntegrationProvider(
  options: {
    readonly shell?: NimiShellElement | null;
    readonly readState?: () => StudioState;
  } = {},
): () => void {
  const readState = options.readState ?? loadStudioState;
  let disposed = false;
  let activeController: AbortController | null = null;
  let activeScopeRef: NimiAppScope | null = null;
  let boundShell: NimiShellElement | null = null;

  const stopCurrent = (): void => {
    activeController?.abort();
    activeController = null;
    activeScopeRef = null;
  };

  const startForScope = (scope: NimiAppScope | null | undefined): void => {
    if (disposed) return;
    if (!scope || scope.signal.aborted) {
      stopCurrent();
      return;
    }
    if (activeScopeRef === scope) return;
    stopCurrent();

    const candidate = (
      scope.client as { integration?: Partial<NimiAppIntegrationProvider> }
    ).integration;
    if (
      !candidate ||
      typeof candidate.registerProvider !== 'function' ||
      typeof candidate.pollProvider !== 'function' ||
      typeof candidate.completeProvider !== 'function' ||
      typeof candidate.unregisterProvider !== 'function'
    ) {
      return;
    }
    const provider = candidate as NimiAppIntegrationProvider;

    const controller = new AbortController();
    activeController = controller;
    activeScopeRef = scope;

    const onScopeAbort = () => controller.abort();
    scope.signal.addEventListener('abort', onScopeAbort, { once: true });

    void serveScene3dIntegrationScope(provider, readState, controller.signal)
      .catch(() => {
        // Provider unavailable or integration.provide not active on this session.
      })
      .finally(() => {
        scope.signal.removeEventListener('abort', onScopeAbort);
        if (activeController === controller) {
          activeController = null;
          activeScopeRef = null;
        }
      });
  };

  const onScopeChange = (event: Event): void => {
    const detail = (event as CustomEvent<{ scope?: NimiAppScope | null }>).detail;
    startForScope(detail?.scope ?? null);
  };

  const onDisconnected = (): void => {
    stopCurrent();
  };

  const onRevoked = (): void => {
    stopCurrent();
  };

  const bind = (shell: NimiShellElement): void => {
    if (disposed || boundShell === shell) return;
    boundShell = shell;
    shell.addEventListener('nimi:scope-change', onScopeChange);
    shell.addEventListener('nimi:disconnected', onDisconnected);
    shell.addEventListener('nimi:revoked', onRevoked);
    startForScope(shell.scope);
  };

  const immediate = options.shell ?? getNimiShell();
  if (immediate) {
    bind(immediate);
  } else if (typeof document !== 'undefined') {
    void waitForNimiShell({ timeoutMs: 15_000 })
      .then((shell) => bind(shell))
      .catch(() => undefined);
  }

  return () => {
    disposed = true;
    stopCurrent();
    if (boundShell) {
      boundShell.removeEventListener('nimi:scope-change', onScopeChange);
      boundShell.removeEventListener('nimi:disconnected', onDisconnected);
      boundShell.removeEventListener('nimi:revoked', onRevoked);
      boundShell = null;
    }
  };
}
