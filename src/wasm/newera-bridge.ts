export interface NewEraRoomSummary {
  readonly id: string;
  readonly name: string;
  readonly areaM2: number;
}

export interface NewEraFurnitureSummary {
  readonly id: string;
  readonly name: string;
  readonly catalog: string;
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly depth: number;
  readonly height: number;
  readonly isOpening: boolean;
}

export interface NewEraProjectSummary {
  readonly name: string;
  readonly revision: number;
  readonly wallCount: number;
  readonly roomCount: number;
  readonly furnitureCount: number;
  readonly levelCount: number;
  readonly totalAreaM2: number;
  readonly rooms: readonly NewEraRoomSummary[];
  readonly furniture: readonly NewEraFurnitureSummary[];
}

export interface NewEraToolOutcome {
  readonly ok: boolean;
  readonly text: string;
  readonly revision: number;
}

export interface NewEraAgentToolSpec {
  readonly name: string;
  readonly description: string;
  readonly inputSchema: Record<string, unknown>;
}

export interface NewEraEngineBridge {
  getProjectSummary(): NewEraProjectSummary;
  exportProjectBytes(): Uint8Array;
  loadProjectBytes(name: string, bytes: Uint8Array): NewEraProjectSummary;
  runAgentTool(toolName: string, args: Record<string, unknown>): NewEraToolOutcome;
  listAgentTools(): NewEraAgentToolSpec[];
}

interface RawNewEraWasmModule {
  default: (options?: { module_or_path: string }) => Promise<unknown>;
  start: (
    canvasId: string,
    name?: string | null,
    bytes?: Uint8Array | null,
    asked?: boolean | null,
  ) => Promise<void>;
  export_project_bytes: () => Uint8Array;
  load_project_bytes: (name: string, bytes: Uint8Array) => string;
  get_project_summary: () => string;
  run_agent_tool: (toolName: string, argsJson: string) => string;
  list_agent_tools: () => string;
}

export interface InitialProjectResult {
  readonly name: string | null;
  readonly bytes: Uint8Array | null;
  readonly asked: boolean;
}

declare global {
  interface Window {
    __neweraBridge?: NewEraEngineBridge;
    neweraReady?: boolean;
  }
}

export async function fetchInitialProject(
  href: string = window.location.href,
  fetcher: typeof fetch = fetch,
): Promise<InitialProjectResult> {
  const page = new URL(href);
  const requested = page.searchParams.get('project');
  let targetUrl = new URL('./demo.newera', page).href;
  let asked = false;

  if (requested) {
    try {
      const resolved = new URL(requested, page);
      if (resolved.origin === page.origin) {
        targetUrl = resolved.href;
        asked = true;
      }
    } catch {
      // Ignore invalid query project URLs and fall back to bundled demo.newera.
    }
  }

  try {
    const response = await fetcher(targetUrl, { credentials: 'same-origin' });
    if (!response.ok) {
      return { name: null, bytes: null, asked };
    }
    const bytes = new Uint8Array(await response.arrayBuffer());
    const contentDisposition = response.headers.get('content-disposition') ?? '';
    const match = /filename="([^"]+)"/u.exec(contentDisposition);
    const fallbackName = decodeURIComponent(targetUrl.split('/').pop() || 'demo.newera');
    return {
      name: match?.[1] ?? fallbackName,
      bytes,
      asked,
    };
  } catch {
    return { name: null, bytes: null, asked };
  }
}

export function createBridgeFromWasmModule(wasm: RawNewEraWasmModule): NewEraEngineBridge {
  return {
    getProjectSummary() {
      return JSON.parse(wasm.get_project_summary()) as NewEraProjectSummary;
    },
    exportProjectBytes() {
      const result = wasm.export_project_bytes();
      return result instanceof Uint8Array ? result : new Uint8Array(result);
    },
    loadProjectBytes(name: string, bytes: Uint8Array) {
      return JSON.parse(wasm.load_project_bytes(name, bytes)) as NewEraProjectSummary;
    },
    runAgentTool(toolName: string, args: Record<string, unknown>) {
      return JSON.parse(
        wasm.run_agent_tool(toolName, JSON.stringify(args)),
      ) as NewEraToolOutcome;
    },
    listAgentTools() {
      return JSON.parse(wasm.list_agent_tools()) as NewEraAgentToolSpec[];
    },
  };
}

let bootPromise: Promise<NewEraEngineBridge> | null = null;

export function resetBootStateForTests(): void {
  bootPromise = null;
}

export function bootNewEraWasm(
  canvasId = 'newera',
  options: {
    readonly importModule?: (url: string) => Promise<RawNewEraWasmModule>;
    readonly fetcher?: typeof fetch;
  } = {},
): Promise<NewEraEngineBridge> {
  if (bootPromise) {
    return bootPromise;
  }

  bootPromise = (async () => {
    const baseHref = window.location.href;
    const jsUrl = new URL('./pkg/newera_editor_web.js', baseHref).href;
    const wasmUrl = new URL('./pkg/newera_editor_web_bg.wasm', baseHref).href;
    const initial = await fetchInitialProject(baseHref, options.fetcher ?? fetch);

    const importer =
      options.importModule ??
      ((url: string) => import(/* @vite-ignore */ url) as Promise<RawNewEraWasmModule>);

    const wasm = await importer(jsUrl);
    await wasm.default({ module_or_path: wasmUrl });
    await wasm.start(canvasId, initial.name, initial.bytes, initial.asked);

    const bridge = createBridgeFromWasmModule(wasm);
    window.__neweraBridge = bridge;
    window.neweraReady = true;
    return bridge;
  })().catch((error) => {
    bootPromise = null;
    throw error;
  });

  return bootPromise;
}
