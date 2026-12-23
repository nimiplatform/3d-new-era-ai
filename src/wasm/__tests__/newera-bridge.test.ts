import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  bootNewEraWasm,
  createBridgeFromWasmModule,
  fetchInitialProject,
  resetBootStateForTests,
} from '../newera-bridge';

describe('newera WASM bridge', () => {
  afterEach(() => {
    resetBootStateForTests();
  });

  it('fetches bundled ./demo.newera by default and blocks cross-origin ?project= URLs', async () => {
    const demoBytes = new Uint8Array([80, 75, 3, 4, 1, 2]);
    const fetcher = vi.fn(async () =>
      new Response(demoBytes, {
        status: 200,
        headers: { 'content-type': 'application/octet-stream' },
      }),
    );

    const defResult = await fetchInitialProject('http://127.0.0.1:4464/', fetcher);
    expect(fetcher).toHaveBeenCalledWith('http://127.0.0.1:4464/demo.newera', {
      credentials: 'same-origin',
    });
    expect(defResult.name).toBe('demo.newera');
    expect(defResult.bytes).toEqual(demoBytes);
    expect(defResult.asked).toBe(false);

    // Cross-origin URL must be ignored and fall back to local demo.newera (zero external relay).
    fetcher.mockClear();
    const blocked = await fetchInitialProject(
      'http://127.0.0.1:4464/?project=https://mcp.3dneweraai.com/account/projects/123',
      fetcher,
    );
    expect(fetcher).toHaveBeenCalledWith('http://127.0.0.1:4464/demo.newera', {
      credentials: 'same-origin',
    });
    expect(blocked.asked).toBe(false);
  });

  it('boots the WASM module once and exposes real bridge methods', async () => {
    const start = vi.fn(async () => {});
    const initDefault = vi.fn(async () => {});
    const raw = {
      default: initDefault,
      start,
      export_project_bytes: () => new Uint8Array([80, 75, 3, 4]),
      load_project_bytes: (name: string) =>
        JSON.stringify({
          name,
          revision: 2,
          wallCount: 4,
          roomCount: 1,
          furnitureCount: 2,
          levelCount: 1,
          totalAreaM2: 20,
          rooms: [],
          furniture: [],
        }),
      get_project_summary: () =>
        JSON.stringify({
          name: 'demo.newera',
          revision: 1,
          wallCount: 10,
          roomCount: 4,
          furnitureCount: 12,
          levelCount: 1,
          totalAreaM2: 72,
          rooms: [],
          furniture: [],
        }),
      run_agent_tool: () => JSON.stringify({ ok: true, text: 'done', revision: 2 }),
      list_agent_tools: () => JSON.stringify([{ name: 'create', description: 'Create', inputSchema: {} }]),
    };

    const bridge = createBridgeFromWasmModule(raw);
    expect(bridge.getProjectSummary().name).toBe('demo.newera');
    expect(bridge.exportProjectBytes()).toEqual(new Uint8Array([80, 75, 3, 4]));

    const fetcher = vi.fn(async () => new Response(new Uint8Array([1, 2, 3]), { status: 200 }));
    const [b1, b2] = await Promise.all([
      bootNewEraWasm('newera', { importModule: async () => raw, fetcher }),
      bootNewEraWasm('newera', { importModule: async () => raw, fetcher }),
    ]);

    expect(b1).toBe(b2);
    expect(initDefault).toHaveBeenCalledTimes(1);
    expect(start).toHaveBeenCalledTimes(1);
  });
});
