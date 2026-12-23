import { afterEach, describe, expect, it, vi } from 'vitest';
import type { NimiRequireRuntimeResult } from '@nimiplatform/app-shell';
import {
  applyProposalToEngine,
  generateFloorPlanProposal,
  parseFloorPlanProposal,
  SCENE_ARCHITECT_SLOT_ID,
} from '../floorplan-ai';
import {
  applySessionSnapshotTransition,
  NIMI_CONNECTION_REQUIRED_REASON_CODE,
  resetLifecycleStateForTests,
  setRequireRuntimeOverride,
} from '../runtime';
import type { NewEraEngineBridge, NewEraProjectSummary } from '../../wasm/newera-bridge';

const SAMPLE_SUMMARY: NewEraProjectSummary = {
  name: 'demo.newera',
  revision: 4,
  wallCount: 12,
  roomCount: 3,
  furnitureCount: 8,
  levelCount: 1,
  totalAreaM2: 64.5,
  rooms: [{ id: 'room-1', name: 'Sala', areaM2: 24.5 }],
  furniture: [],
};

const SAMPLE_TOOLS = [
  { name: 'create', description: 'Create walls or rooms', inputSchema: {} },
  { name: 'place', description: 'Place catalog furniture', inputSchema: {} },
  { name: 'file', description: 'Blocked file tool', inputSchema: {} },
];

describe('AI Floor-Plan Architect', () => {
  afterEach(() => {
    resetLifecycleStateForTests();
  });

  it('parses structured CAD tool calls and strips blocked file/export tools', () => {
    const allowed = new Set(['create', 'place']);
    const parsed = parseFloorPlanProposal(
      '```json\n{"summary":"Add desk","toolCalls":[{"tool":"place","args":{"catalog":"desk","x":120,"y":180}},{"tool":"file","args":{"action":"save"}},{"tool":"export","args":{}}]}\n```',
      allowed,
    );

    expect(parsed.summary).toBe('Add desk');
    expect(parsed.toolCalls).toEqual([
      { tool: 'place', args: { catalog: 'desk', x: 120, y: 180 } },
    ]);
  });

  it('returns connection-required without error when runtime is disconnected', async () => {
    setRequireRuntimeOverride(async () => ({
      ok: false,
      reason: 'disconnected',
      reasonCode: NIMI_CONNECTION_REQUIRED_REASON_CODE,
      prompted: true,
      slotId: SCENE_ARCHITECT_SLOT_ID,
    }));

    const result = await generateFloorPlanProposal('Add a study desk', SAMPLE_SUMMARY, SAMPLE_TOOLS);
    expect(result).toEqual({
      status: 'connection-required',
      reason: 'disconnected',
      prompted: true,
    });
  });

  it('discards stale streamed AI responses and cancels subscription when revocation occurs mid-flight', async () => {
    let resolveDelta!: () => void;
    let markStreamOpened!: () => void;
    const streamOpened = new Promise<void>((resolve) => {
      markStreamOpened = resolve;
    });
    const waitGate = new Promise<void>((resolve) => {
      resolveDelta = resolve;
    });
    const cancel = vi.fn(async () => {});

    const subscription = {
      cancel,
      async *[Symbol.asyncIterator]() {
        markStreamOpened();
        await waitGate;
        yield {
          type: 'delta' as const,
          sequence: '1',
          traceId: 'trace-1',
          itemIndex: 0,
          text: JSON.stringify({
            summary: 'Late response',
            toolCalls: [{ tool: 'place', args: { catalog: 'sofa' } }],
          }),
        };
      },
    };

    setRequireRuntimeOverride(async () => ({
      ok: true,
      scope: {
        viewKey: 'view-a',
        signal: new AbortController().signal,
        features: { modelSettings: true },
        client: {
          ai: {
            text: {
              streamTurn: vi.fn(async () => subscription),
            },
          },
        },
      },
    } as unknown as NimiRequireRuntimeResult));

    const pending = generateFloorPlanProposal('Place a sofa', SAMPLE_SUMMARY, SAMPLE_TOOLS);
    await streamOpened;

    // Revocation advances epoch while the stream is actively open and mid-flight.
    applySessionSnapshotTransition({
      revoked: true,
      view: null,
      identity: { status: 'signed-out' },
    });

    resolveDelta();
    const outcome = await pending;
    expect(cancel).toHaveBeenCalledTimes(1);
    expect(outcome).toEqual({ status: 'stale' });
  });

  it('applies approved tool calls directly through the real engine bridge', () => {
    const runAgentTool = vi.fn(() => ({ ok: true, text: 'Placed desk', revision: 5 }));
    const updatedSummary: NewEraProjectSummary = {
      ...SAMPLE_SUMMARY,
      revision: 5,
      furnitureCount: 9,
    };
    const bridge: NewEraEngineBridge = {
      getProjectSummary: vi.fn(() => updatedSummary),
      exportProjectBytes: vi.fn(() => new Uint8Array([80, 75, 3, 4])),
      loadProjectBytes: vi.fn(() => updatedSummary),
      runAgentTool,
      listAgentTools: vi.fn(() => SAMPLE_TOOLS),
    };

    const applied = applyProposalToEngine(bridge, {
      summary: 'Place a desk',
      toolCalls: [{ tool: 'place', args: { catalog: 'desk', x: 100, y: 200 } }],
    });

    expect(runAgentTool).toHaveBeenCalledWith('place', { catalog: 'desk', x: 100, y: 200 });
    expect(applied.summary.furnitureCount).toBe(9);
    expect(applied.steps).toHaveLength(1);
    expect(applied.steps[0]?.outcome.ok).toBe(true);
  });
});
