import { execFileSync } from 'node:child_process';
import {
  cpSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
} from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const WASM_TARGET = 'wasm32-unknown-unknown';

const pkgDir = path.join(repoRoot, 'public', 'pkg');
const wasmOut = path.join(pkgDir, 'newera_editor_web_bg.wasm');
const jsOut = path.join(pkgDir, 'newera_editor_web.js');
const targetWasm = path.join(
  repoRoot,
  'target',
  WASM_TARGET,
  'release',
  'newera_editor_web.wasm',
);

export function resolveWasmBindgen({
  env = process.env,
  home = homedir(),
  platform = process.platform,
  exists = existsSync,
} = {}) {
  const cargoHome = env.CARGO_HOME?.trim() || path.join(home, '.cargo');
  const cargoBin = path.join(
    cargoHome,
    'bin',
    platform === 'win32' ? 'wasm-bindgen.exe' : 'wasm-bindgen',
  );
  if (exists(cargoBin)) return cargoBin;
  return 'wasm-bindgen';
}

export function readCargoLockPackageVersion(lockContent, packageName) {
  const blocks = lockContent.split(/^\[\[package\]\]\r?\n/m);
  const namePattern = new RegExp(
    `^name\\s*=\\s*"${packageName.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}"\\s*$`,
    'm',
  );
  for (const block of blocks) {
    if (!namePattern.test(block)) continue;
    const versionMatch = block.match(/^version\s*=\s*"([^"]+)"\s*$/m);
    if (versionMatch) return versionMatch[1];
  }
  throw new Error(`Could not locate package "${packageName}" version in Cargo.lock.`);
}

export function parseWasmBindgenVersion(versionOutput) {
  if (typeof versionOutput !== 'string') return null;
  const match = versionOutput.match(/wasm-bindgen\s+([0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9A-Za-z.-]+)?)/);
  return match ? match[1] : null;
}

export function ensureWasmTarget({ exec = execFileSync } = {}) {
  try {
    const installed = exec('rustup', ['target', 'list', '--installed'], {
      cwd: repoRoot,
      encoding: 'utf8',
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    const targets = installed
      .split(/\r?\n/)
      .map((line) => line.trim())
      .filter(Boolean);
    if (!targets.includes(WASM_TARGET)) {
      console.log(`[build-wasm] Installing missing Rust target ${WASM_TARGET} via rustup...`);
      exec('rustup', ['target', 'add', WASM_TARGET], {
        cwd: repoRoot,
        stdio: 'inherit',
      });
      return { installed: true, target: WASM_TARGET };
    }
    return { installed: false, target: WASM_TARGET };
  } catch (error) {
    if (error && error.code === 'ENOENT') {
      console.warn(
        `[build-wasm] rustup not found on PATH; assuming cargo already has ${WASM_TARGET}.`,
      );
      return { installed: false, target: WASM_TARGET };
    }
    throw error;
  }
}

export function ensureWasmBindgen({
  projectRoot = repoRoot,
  exec = execFileSync,
  resolveBin = resolveWasmBindgen,
  readFile = readFileSync,
} = {}) {
  const lockPath = path.join(projectRoot, 'Cargo.lock');
  const expectedVersion = readCargoLockPackageVersion(readFile(lockPath, 'utf8'), 'wasm-bindgen');

  const checkBin = (binPath) => {
    try {
      const out = exec(binPath, ['--version'], {
        encoding: 'utf8',
        stdio: ['ignore', 'pipe', 'pipe'],
      });
      return parseWasmBindgenVersion(out);
    } catch {
      return null;
    }
  };

  const initialBin = resolveBin();
  const installedVersion = checkBin(initialBin);
  if (installedVersion === expectedVersion) {
    return initialBin;
  }

  console.log(
    `[build-wasm] Installing wasm-bindgen-cli@${expectedVersion} (found ${installedVersion ?? 'none'})...`,
  );
  exec(
    'cargo',
    [
      'install',
      '--locked',
      '--force',
      'wasm-bindgen-cli',
      '--version',
      expectedVersion,
    ],
    { cwd: tmpdir(), stdio: 'inherit' },
  );

  const resolvedAfterInstall = resolveBin();
  const verifiedVersion = checkBin(resolvedAfterInstall);
  if (verifiedVersion !== expectedVersion) {
    throw new Error(
      `Expected wasm-bindgen ${expectedVersion} after installation, got ${verifiedVersion ?? 'none'} (${resolvedAfterInstall}).`,
    );
  }
  return resolvedAfterInstall;
}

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

function needsWasmRebuild(force) {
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

export function buildWasm({ force = false } = {}) {
  if (needsWasmRebuild(force)) {
    ensureWasmTarget();
    const wasmBindgenBin = ensureWasmBindgen({ projectRoot: repoRoot });

    console.log(
      '[build-wasm] Compiling real upstream newera-editor-web (wasm32-unknown-unknown --release)...',
    );
    execFileSync(
      'cargo',
      [
        'build',
        '--manifest-path',
        path.join(repoRoot, 'Cargo.toml'),
        '-p',
        'newera-editor-web',
        '--target',
        WASM_TARGET,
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
      wasmBindgenBin,
      ['--target', 'web', '--no-typescript', '--out-dir', pkgDir, targetWasm],
      { cwd: repoRoot, stdio: 'inherit' },
    );
  } else {
    console.log('[build-wasm] Using up-to-date public/pkg/newera_editor_web_bg.wasm');
  }

  syncStaticAssets();
  console.log('[build-wasm] Synced demo.newera, render-worker.js, and seating assets into public/.');
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const force = process.argv.includes('--force') || process.env.BUILD_WASM === '1';
  buildWasm({ force });
}
