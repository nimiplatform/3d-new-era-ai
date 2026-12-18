import type { NimiAppIntegrationProvider } from '@nimiplatform/sdk/app';
import { describe, expect, it, vi } from 'vitest';
import { createInitialStudioState } from '../../scene3d/storage';
import {
  dispatchScene3dIntegrationOperation,
  SCENE3D_INTEGRATION_ID,
  SCENE3D_INTEGRATION_OPERATIONS,
  SCENES_GET_SUMMARY_OP,
  SCENES_LIST_PROJECTS_OP,
  selectSceneProjectsCatalog,
  selectSceneProjectSummary,
  serveScene3dIntegrationScope,
} from '../scenes-provider';

describe('3D New Era AI scenes.v1 cross-app integration provider', () => {
  it('declares scenes.list_projects and scenes.get_summary with read effect, retryPolicy none, supportsCancel false', () => {
    expect(SCENE3D_INTEGRATION_ID).toBe('io.github.nimiplatform.3d-new-era-ai.scenes.v1');
    expect(SCENE3D_INTEGRATION_OPERATIONS).toHaveLength(2);

    const names = SCENE3D_INTEGRATION_OPERATIONS.map((op) => op.name);
    expect(names).toEqual([SCENES_LIST_PROJECTS_OP, SCENES_GET_SUMMARY_OP]);

    for (const op of SCENE3D_INTEGRATION_OPERATIONS) {
      expect(op.effect).toBe('read');
      expect(op.retryPolicy).toBe('none');
      expect(op.supportsCancel).toBe(false);
      expect(() => JSON.parse(op.inputSchemaJson)).not.toThrow();
      expect(() => JSON.parse(op.outputSchemaJson)).not.toThrow();
    }
  });

  it('returns local 3D project catalog with object counts and triangle budgets via scenes.list_projects', () => {
    const state = createInitialStudioState();
    const catalog = selectSceneProjectsCatalog(state, { limit: 10 }, '2026-12-18T12:00:00.000Z');

    expect(catalog.totalProjects).toBe(3);
    expect(catalog.activeProjectId).toBe('proj_pavilion');
    expect(catalog.projects).toHaveLength(3);
    expect(catalog.projects[0]?.isActive).toBe(true);
    expect(catalog.projects[0]?.objectCount).toBeGreaterThan(8);
    expect(catalog.projects[0]?.estimatedTriangles).toBeGreaterThan(1000);
  });

  it('returns detailed geometry histogram, bounds, and mesh summary via scenes.get_summary', () => {
    const state = createInitialStudioState();
    const summary = selectSceneProjectSummary(
      state,
      { projectId: 'proj_observatory' },
      '2026-12-18T12:00:00.000Z',
    );

    expect(summary.project.id).toBe('proj_observatory');
    expect(summary.project.lightingPreset).toBe('sunset-warm');
    expect(summary.geometryHistogram.icosahedron).toBeGreaterThanOrEqual(2);
    expect(summary.geometryHistogram.torus).toBe(2);
    expect(summary.bounds.size[1]).toBeGreaterThan(2);
    expect(summary.objects.length).toBe(summary.project.objectCount);
  });

  it('returns explicit error codes for invalid JSON, unknown project, and unsupported operation', () => {
    const state = createInitialStudioState();
    const readState = () => state;

    expect(() =>
      dispatchScene3dIntegrationOperation(readState, SCENES_LIST_PROJECTS_OP, '{bad-json'),
    ).toThrow('SCENE3D_INVALID_INPUT');

    expect(() =>
      dispatchScene3dIntegrationOperation(
        readState,
        SCENES_GET_SUMMARY_OP,
        JSON.stringify({ projectId: 'does_not_exist' }),
      ),
    ).toThrow('SCENE3D_PROJECT_NOT_FOUND');

    expect(() =>
      dispatchScene3dIntegrationOperation(readState, 'scenes.delete_all', '{}'),
    ).toThrow('SCENE3D_UNSUPPORTED_OPERATION');
  });

  it('registers, polls, completes both operations, and unregisters cleanly when scope aborts', async () => {
    const state = createInitialStudioState();
    const controller = new AbortController();

    const completed: Array<{ callId: string; resultJson: string; errorCode: string }> = [];
    let pollCount = 0;

    const mockProvider: NimiAppIntegrationProvider = {
      registerProvider: vi.fn().mockResolvedValue({
        targetRef: 'target_scene3d_01',
        integrationId: SCENE3D_INTEGRATION_ID,
      }),
      pollProvider: vi.fn().mockImplementation(async () => {
        pollCount += 1;
        if (pollCount === 1) {
          return {
            calls: [
              {
                callId: 'call_1',
                targetRef: 'target_scene3d_01',
                operation: SCENES_LIST_PROJECTS_OP,
                inputJson: '{}',
              },
              {
                callId: 'call_2',
                targetRef: 'target_scene3d_01',
                operation: SCENES_GET_SUMMARY_OP,
                inputJson: JSON.stringify({ projectId: 'proj_cyber_desk' }),
              },
            ],
          };
        }
        controller.abort();
        return { calls: [] };
      }),
      completeProvider: vi.fn().mockImplementation(async (payload) => {
        completed.push(payload);
        return { ok: true };
      }),
      unregisterProvider: vi.fn().mockResolvedValue({ ok: true }),
    } as unknown as NimiAppIntegrationProvider;

    await serveScene3dIntegrationScope(
      mockProvider,
      () => state,
      controller.signal,
      { nowIso: () => '2026-12-18T12:00:00.000Z' },
    );

    expect(mockProvider.registerProvider).toHaveBeenCalledTimes(1);
    expect(completed).toHaveLength(2);
    expect(completed[0]?.errorCode).toBe('');
    expect(JSON.parse(completed[0]!.resultJson).totalProjects).toBe(3);
    expect(completed[1]?.errorCode).toBe('');
    expect(JSON.parse(completed[1]!.resultJson).project.name).toBe('Cyberpunk Desk Diorama');
    expect(mockProvider.unregisterProvider).toHaveBeenCalledWith({
      targetRef: 'target_scene3d_01',
    });
  });
});
