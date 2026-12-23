import { cpSync, existsSync, mkdirSync, rmSync } from 'node:fs';
import path from 'node:path';
import type { Plugin } from 'vite';

const RELEASE_PREFIX_DECLARATION = "const HOSTED_WEB_RELEASE_PREFIX = '';";

export const REQUIRED_NEWERA_RELEASE_ASSETS = [
  'pkg/newera_editor_web.js',
  'pkg/newera_editor_web_bg.wasm',
  'render-worker.js',
] as const;

export function extractHostedWebReleaseDir(assetsDir: string | undefined): string | null {
  if (typeof assetsDir !== 'string') return null;
  const normalized = assetsDir.replace(/\\/g, '/').replace(/^\/+|\/+$/gu, '');
  const match = /^(_releases\/[^/]+)(?:\/|$)/u.exec(normalized);
  return match ? match[1] : null;
}

export function rewriteReleaseAssetPrefix(code: string, releaseDir: string | null): string {
  if (!releaseDir) return code;
  if (!code.includes(RELEASE_PREFIX_DECLARATION)) {
    throw new Error('Expected HOSTED_WEB_RELEASE_PREFIX constant in src/wasm/newera-bridge.ts');
  }
  return code.replace(
    RELEASE_PREFIX_DECLARATION,
    `const HOSTED_WEB_RELEASE_PREFIX = ${JSON.stringify(releaseDir)};`,
  );
}

export function relocateHostedWebAssets(outDir: string, releaseDir: string | null): void {
  if (!releaseDir) return;
  if (!/^_releases\/[^/\\]+$/u.test(releaseDir)) {
    throw new Error(`Invalid hosted Web release directory: ${releaseDir}`);
  }
  const resolvedOutDir = path.resolve(outDir);
  const targetReleaseRoot = path.resolve(resolvedOutDir, releaseDir);
  if (!targetReleaseRoot.startsWith(resolvedOutDir + path.sep)) {
    throw new Error(`Refusing to emit release assets outside output dir: ${targetReleaseRoot}`);
  }

  const sourcePkgDir = path.resolve(resolvedOutDir, 'pkg');
  const targetPkgDir = path.resolve(targetReleaseRoot, 'pkg');
  if (existsSync(sourcePkgDir)) {
    mkdirSync(path.dirname(targetPkgDir), { recursive: true });
    rmSync(targetPkgDir, { recursive: true, force: true });
    cpSync(sourcePkgDir, targetPkgDir, { recursive: true });
    rmSync(sourcePkgDir, { recursive: true, force: true });
  }

  const sourceWorkerFile = path.resolve(resolvedOutDir, 'render-worker.js');
  const targetWorkerFile = path.resolve(targetReleaseRoot, 'render-worker.js');
  if (existsSync(sourceWorkerFile)) {
    mkdirSync(path.dirname(targetWorkerFile), { recursive: true });
    cpSync(sourceWorkerFile, targetWorkerFile);
    rmSync(sourceWorkerFile, { force: true });
  }

  if (existsSync(sourcePkgDir)) {
    throw new Error(`Unversioned pkg/ directory still exists outside ${releaseDir}: ${sourcePkgDir}`);
  }
  if (existsSync(sourceWorkerFile)) {
    throw new Error(`Unversioned render-worker.js still exists outside ${releaseDir}: ${sourceWorkerFile}`);
  }

  for (const relPath of REQUIRED_NEWERA_RELEASE_ASSETS) {
    const expectedPath = path.resolve(targetReleaseRoot, relPath);
    if (!existsSync(expectedPath)) {
      throw new Error(`Missing required hosted Web asset in ${releaseDir}: ${expectedPath}`);
    }
  }
}

export function nimiNewEraHostedWebAssetsPlugin(repoRoot: string): Plugin {
  const neweraBridgePath = path.resolve(repoRoot, 'src', 'wasm', 'newera-bridge.ts').replace(/\\/g, '/');
  let resolvedOutDir = '';
  let hostedWebReleaseDir: string | null = null;

  return {
    name: 'nimi-newera-hosted-web-assets',
    enforce: 'pre',
    configResolved(config) {
      resolvedOutDir = path.resolve(config.root, config.build.outDir);
      hostedWebReleaseDir = extractHostedWebReleaseDir(config.build.assetsDir);
    },
    transform(code, id) {
      if (!hostedWebReleaseDir) return null;
      const normalized = id.split('?', 1)[0].replace(/\\/g, '/');
      if (normalized === neweraBridgePath) {
        return { code: rewriteReleaseAssetPrefix(code, hostedWebReleaseDir), map: null };
      }
      return null;
    },
    writeBundle: {
      order: 'pre',
      sequential: true,
      handler(writeOptions) {
        const targetOutDir = writeOptions.dir ?? resolvedOutDir;
        if (!targetOutDir) return;
        relocateHostedWebAssets(targetOutDir, hostedWebReleaseDir);
      },
    },
    closeBundle() {
      if (!resolvedOutDir) return;
      relocateHostedWebAssets(resolvedOutDir, hostedWebReleaseDir);
    },
  };
}
