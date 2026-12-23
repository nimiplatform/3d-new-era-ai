import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { nimiAppVitePlugin } from '@nimiplatform/app-tools/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';
import { nimiNewEraHostedWebAssetsPlugin } from './scripts/hosted-web-assets';

const repoRoot = path.dirname(fileURLToPath(import.meta.url));

export default defineConfig(({ mode }) => {
  const isWebRelease = mode === 'web-release';
  const isWebCarrier =
    mode === 'web' || isWebRelease || process.env.NIMI_APP_CARRIER === 'web';
  const outDir = path.resolve(repoRoot, isWebCarrier ? 'dist-web' : 'dist/renderer');

  return {
    root: repoRoot,
    base: isWebCarrier ? '/' : './',
    cacheDir: path.resolve(repoRoot, '.vite'),
    plugins: [
      nimiNewEraHostedWebAssetsPlugin(repoRoot),
      nimiAppVitePlugin({
        root: repoRoot,
        ...(isWebCarrier ? { env: { NIMI_APP_CARRIER: 'web' } } : {}),
      }),
      tailwindcss(),
      react(),
    ],
    resolve: {
      alias: {
        '@': path.resolve(repoRoot, 'src'),
      },
    },
    build: {
      outDir,
      emptyOutDir: true,
      sourcemap: false,
      minify: true,
      chunkSizeWarningLimit: 1200,
    },
    server: {
      host: '127.0.0.1',
      port: 4464,
      strictPort: true,
      watch: {
        ignored: [
          '**/target/**',
          '**/public/pkg/**',
          '**/.nimi/local/**',
          '**/dist/**',
          '**/dist-web/**',
        ],
      },
    },
  };
});
