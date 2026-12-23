import { execFileSync } from 'node:child_process';
import {
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  rmSync,
  statSync,
} from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const force = process.argv.includes('--force');

const pkgDir = path.join(repoRoot, 'public', 'pkg');
const wasmOut = path.join(pkgDir, 'newera_editor_web_bg.wasm');
const jsOut = path.join(pkgDir, 'newera_editor_web.js');
const targetWasm = path.join(
  repoRoot,
  'target',
  'wasm32-unknown-unknown',
  'release',
  'newera_editor_web.wasm',
);

function newestMtimeMs(dirPath) {
  let newest = 0;
  if (!existsSync(dirPath)) return newest;
  const stack = [dirPath];
  while (stack.length > 0) {
    const current = stack.pop();
    const stat = statSync(current);
    if (stat.isFile()) {
      if (stat.mtimeMs > newest) newest = stat.mtimeMs;
    } else if (stat.isDirectory()) {
      for (const entry of readdirSync(current, { withFileTypes: true })) {
        if (entry.name === 'target' || entry.name === 'node_modules') continue;
        stack.push(path.join(current, entry.name));
      }
    }
  }
  return newest;
}

function needsWasmRebuild() {
  if (force) return true;
  if (!existsSync(wasmOut) || !existsSync(jsOut)) return true;
  const outputMtime = Math.min(statSync(wasmOut).mtimeMs, statSync(jsOut).mtimeMs);
  const cargoTomlMtime = existsSync(path.join(repoRoot, 'Cargo.toml'))
    ? statSync(path.join(repoRoot, 'Cargo.toml')).mtimeMs
    : 0;
  const cargoLockMtime = existsSync(path.join(repoRoot, 'Cargo.lock'))
    ? statSync(path.join(repoRoot, 'Cargo.lock')).mtimeMs
    : 0;
  const cratesMtime = newestMtimeMs(path.join(repoRoot, 'crates'));
  return Math.max(cargoTomlMtime, cargoLockMtime, cratesMtime) > outputMtime;
}

function syncStaticAssets() {
  const publicDir = path.join(repoRoot, 'public');
  mkdirSync(publicDir, { recursive: true });

  const demoSrc = path.join(repoRoot, 'web', 'demo.newera');
  if (!existsSync(demoSrc)) {
    throw new Error(`Missing upstream demo project: ${demoSrc}`);
  }
  cpSync(demoSrc, path.join(publicDir, 'demo.newera'));

  const workerSrc = path.join(repoRoot, 'web', 'editor', 'render-worker.js');
  if (existsSync(workerSrc)) {
    cpSync(workerSrc, path.join(publicDir, 'render-worker.js'));
  }

  const seatingSrc = path.join(repoRoot, 'crates', 'newera-catalog', 'assets', 'seating');
  const seatingDst = path.join(publicDir, 'assets', 'seating');
  if (existsSync(seatingSrc)) {
    rmSync(seatingDst, { recursive: true, force: true });
    mkdirSync(path.dirname(seatingDst), { recursive: true });
    cpSync(seatingSrc, seatingDst, { recursive: true });
  }
}

function ensureWasmTarget() {
  try {
    const installed = execFileSync('rustup', ['target', 'list', '--installed'], {
      cwd: repoRoot,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    const targets = installed
      .split(/\r?\n/)
      .map((line) => line.trim())
      .filter(Boolean);
    if (!targets.includes('wasm32-unknown-unknown')) {
      console.log('[build-wasm] Installing missing Rust target wasm32-unknown-unknown via rustup...');
      execFileSync('rustup', ['target', 'add', 'wasm32-unknown-unknown'], {
        cwd: repoRoot,
        stdio: 'inherit',
      });
    }
  } catch (error) {
    if (error && error.code === 'ENOENT') {
      console.warn(
        '[build-wasm] rustup not found on PATH; assuming cargo already has wasm32-unknown-unknown.',
      );
      return;
    }
    throw error;
  }
}

if (needsWasmRebuild()) {
  ensureWasmTarget();
  console.log('[build-wasm] Compiling real upstream newera-editor-web (wasm32-unknown-unknown --release)...');
  execFileSync(
    'cargo',
    [
      'build',
      '--manifest-path',
      path.join(repoRoot, 'Cargo.toml'),
      '-p',
      'newera-editor-web',
      '--target',
      'wasm32-unknown-unknown',
      '--release',
    ],
    { cwd: repoRoot, stdio: 'inherit' },
  );

  if (!existsSync(targetWasm)) {
    throw new Error(`Expected compiled WASM artifact at ${targetWasm}`);
  }

  rmSync(pkgDir, { recursive: true, force: true });
  mkdirSync(pkgDir, { recursive: true });

  console.log('[build-wasm] Running wasm-bindgen --target web --no-typescript...');
  execFileSync(
    'wasm-bindgen',
    ['--target', 'web', '--no-typescript', '--out-dir', pkgDir, targetWasm],
    { cwd: repoRoot, stdio: 'inherit' },
  );
} else {
  console.log('[build-wasm] Using up-to-date public/pkg/newera_editor_web_bg.wasm');
}

syncStaticAssets();
console.log('[build-wasm] Synced demo.newera, render-worker.js, and seating assets into public/.');
