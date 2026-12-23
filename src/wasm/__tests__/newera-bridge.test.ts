import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { afterEach, describe, expect, it, vi } from 'vitest';
import {
  extractHostedWebReleaseDir,
  relocateHostedWebAssets,
  rewriteReleaseAssetPrefix,
} from '../../../scripts/hosted-web-assets';
import {
  bootNewEraWasm,
  createBridgeFromWasmModule,
  fetchInitialProject,
  resetBootStateForTests,
  resolveNewEraAssetUrl,
  resolveNewEraRuntimeAssetUrls,
} from '../newera-bridge';

interface BuildWasmScriptModule {
  readonly readCargoLockPackageVersion: (lockContent: string, packageName: string) => string;
  readonly parseWasmBindgenVersion: (versionOutput: string) => string | null;
  readonly ensureWasmBindgen: (options: {
    readonly projectRoot: string;
    readonly exec: (cmd: string, args: string[], opts?: unknown) => string;
    readonly resolveBin: () => string;
    readonly readFile: (filePath: string, encoding: string) => string;
  }) => string;
}

describe('newera WASM bridge', () => {
  afterEach(() => {
    resetBootStateForTests();
    document.body.removeAttribute('data-wasm-module-url');
    document.body.removeAttribute('data-render-worker-url');
  });

  it('resolves WASM and worker URLs cleanly for managed-web, dev, and versioned hosted Web release modes', () => {
    const managedWeb = resolveNewEraRuntimeAssetUrls({
      baseHref: 'file:///C:/Nimi/apps/3d-new-era-ai/payload/index.html',
      baseUrl: './',
      releasePrefix: '',
    });
    expect(managedWeb).toEqual({
      jsUrl: 'file:///C:/Nimi/apps/3d-new-era-ai/payload/pkg/newera_editor_web.js',
      wasmUrl: 'file:///C:/Nimi/apps/3d-new-era-ai/payload/pkg/newera_editor_web_bg.wasm',
      workerUrl: 'file:///C:/Nimi/apps/3d-new-era-ai/payload/render-worker.js',
    });

    const localWeb = resolveNewEraRuntimeAssetUrls({
      baseHref: 'http://127.0.0.1:4464/',
      baseUrl: '/',
      releasePrefix: '',
    });
    expect(localWeb).toEqual({
      jsUrl: 'http://127.0.0.1:4464/pkg/newera_editor_web.js',
      wasmUrl: 'http://127.0.0.1:4464/pkg/newera_editor_web_bg.wasm',
      workerUrl: 'http://127.0.0.1:4464/render-worker.js',
    });

    const hostedRelease = resolveNewEraRuntimeAssetUrls({
      baseHref: 'https://3d-new-era-ai.app.nimi.ai/projects/floor-1',
      baseUrl: '/',
      releasePrefix: '_releases/3.13.1',
    });
    expect(hostedRelease).toEqual({
      jsUrl: 'https://3d-new-era-ai.app.nimi.ai/_releases/3.13.1/pkg/newera_editor_web.js',
      wasmUrl: 'https://3d-new-era-ai.app.nimi.ai/_releases/3.13.1/pkg/newera_editor_web_bg.wasm',
      workerUrl: 'https://3d-new-era-ai.app.nimi.ai/_releases/3.13.1/render-worker.js',
    });

    expect(
      resolveNewEraAssetUrl('./pkg/newera_editor_web.js', {
        baseHref: 'http://127.0.0.1:4173/',
        releasePrefix: '/_releases/3.13.1/',
      }),
    ).toBe('http://127.0.0.1:4173/_releases/3.13.1/pkg/newera_editor_web.js');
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

  it('boots the WASM module once, exposes real bridge methods, and stamps resolved module URLs on document.body', async () => {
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

    const importModule = vi.fn(async () => raw);
    const fetcher = vi.fn(async () => new Response(new Uint8Array([1, 2, 3]), { status: 200 }));
    const [b1, b2] = await Promise.all([
      bootNewEraWasm('newera', {
        importModule,
        fetcher,
        assetOptions: {
          baseHref: 'http://127.0.0.1:4173/',
          releasePrefix: '_releases/3.13.1',
        },
      }),
      bootNewEraWasm('newera', { importModule, fetcher }),
    ]);

    expect(b1).toBe(b2);
    expect(importModule).toHaveBeenCalledWith(
      'http://127.0.0.1:4173/_releases/3.13.1/pkg/newera_editor_web.js',
    );
    expect(initDefault).toHaveBeenCalledWith({
      module_or_path: 'http://127.0.0.1:4173/_releases/3.13.1/pkg/newera_editor_web_bg.wasm',
    });
    expect(document.body.getAttribute('data-wasm-module-url')).toBe(
      'http://127.0.0.1:4173/_releases/3.13.1/pkg/newera_editor_web.js',
    );
    expect(document.body.getAttribute('data-render-worker-url')).toBe(
      'http://127.0.0.1:4173/_releases/3.13.1/render-worker.js',
    );
    expect(start).toHaveBeenCalledTimes(1);
  });

  it('relocates pkg/ and render-worker.js under _releases/<version>/ without root duplicates', () => {
    expect(extractHostedWebReleaseDir('_releases/3.13.1/assets')).toBe('_releases/3.13.1');
    expect(extractHostedWebReleaseDir('assets')).toBeNull();

    const rewritten = rewriteReleaseAssetPrefix(
      "const HOSTED_WEB_RELEASE_PREFIX = '';",
      '_releases/3.13.1',
    );
    expect(rewritten).toBe('const HOSTED_WEB_RELEASE_PREFIX = "_releases/3.13.1";');

    const tempOutDir = mkdtempSync(path.join(tmpdir(), 'newera-release-layout-'));
    try {
      mkdirSync(path.join(tempOutDir, 'pkg'), { recursive: true });
      writeFileSync(path.join(tempOutDir, 'pkg', 'newera_editor_web.js'), 'export default () => {};');
      writeFileSync(path.join(tempOutDir, 'pkg', 'newera_editor_web_bg.wasm'), 'wasm-bytes');
      writeFileSync(path.join(tempOutDir, 'render-worker.js'), 'self.onmessage = () => {};');
      writeFileSync(path.join(tempOutDir, 'demo.newera'), 'demo-bytes');

      relocateHostedWebAssets(tempOutDir, '_releases/3.13.1');
      // Calling a second time (closeBundle after writeBundle) must be idempotent.
      relocateHostedWebAssets(tempOutDir, '_releases/3.13.1');

      expect(existsSync(path.join(tempOutDir, 'pkg'))).toBe(false);
      expect(existsSync(path.join(tempOutDir, 'render-worker.js'))).toBe(false);
      expect(existsSync(path.join(tempOutDir, 'demo.newera'))).toBe(true);
      expect(
        existsSync(path.join(tempOutDir, '_releases', '3.13.1', 'pkg', 'newera_editor_web.js')),
      ).toBe(true);
      expect(
        existsSync(
          path.join(tempOutDir, '_releases', '3.13.1', 'pkg', 'newera_editor_web_bg.wasm'),
        ),
      ).toBe(true);
      expect(existsSync(path.join(tempOutDir, '_releases', '3.13.1', 'render-worker.js'))).toBe(
        true,
      );
    } finally {
      rmSync(tempOutDir, { recursive: true, force: true });
    }
  });

  it('bootstraps pinned wasm-bindgen-cli matching Cargo.lock when missing or mismatched', async () => {
    const scriptUrl = pathToFileURL(path.resolve(process.cwd(), 'scripts', 'build-wasm.mjs')).href;
    const mod = (await import(/* @vite-ignore */ scriptUrl)) as BuildWasmScriptModule;

    const repoLock = readFileSync(path.resolve(process.cwd(), 'Cargo.lock'), 'utf8');
    expect(mod.readCargoLockPackageVersion(repoLock, 'wasm-bindgen')).toBe('0.2.129');
    expect(mod.parseWasmBindgenVersion('wasm-bindgen 0.2.129\n')).toBe('0.2.129');

    let installed = false;
    const calls: Array<{ cmd: string; args: string[] }> = [];
    const bin = mod.ensureWasmBindgen({
      projectRoot: process.cwd(),
      resolveBin: () => '/home/runner/.cargo/bin/wasm-bindgen',
      readFile: () => '[[package]]\nname = "wasm-bindgen"\nversion = "0.2.129"\n',
      exec: (cmd, args) => {
        calls.push({ cmd, args });
        if (cmd === 'cargo' && args[0] === 'install') {
          installed = true;
          return '';
        }
        if (args[0] === '--version') {
          if (!installed) throw new Error('ENOENT');
          return 'wasm-bindgen 0.2.129\n';
        }
        return '';
      },
    });

    expect(bin).toBe('/home/runner/.cargo/bin/wasm-bindgen');
    expect(calls.some((c) => c.cmd === 'cargo' && c.args.includes('wasm-bindgen-cli') && c.args.includes('0.2.129'))).toBe(true);
  });
});
