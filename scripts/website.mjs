#!/usr/bin/env node
// Builds rune-website for wasm32 and serves the official website preview.
// Usage: node scripts/website.mjs [--release] [--build-only] [--serve-only] [--port 4173]
//
// Requires the wasm32-unknown-unknown target and a wasm-bindgen CLI matching Cargo.lock.

import { spawnSync } from 'node:child_process';
import { createServer } from 'node:http';
import { copyFileSync, existsSync, mkdirSync, readFileSync, rmSync, statSync } from 'node:fs';
import { homedir } from 'node:os';
import { dirname, extname, join, normalize, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '..');
const outDir = join(root, 'target/website');
const template = join(root, 'website/web/index.html');
const portArg = process.argv.indexOf('--port');
const port = Number(portArg > 0 ? process.argv[portArg + 1] : process.env.PORT ?? 4173);
const host = process.env.HOST ?? '127.0.0.1';
const release = process.argv.includes('--release');
const buildOnly = process.argv.includes('--build-only');
const serveOnly = process.argv.includes('--serve-only');

const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.wasm': 'application/wasm',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
};

function fail(message) {
  console.error(`[website] ${message}`);
  process.exit(1);
}

function run(command, args) {
  const result = spawnSync(command, args, { cwd: root, stdio: 'inherit' });
  if (result.error) fail(`failed to run ${command}: ${result.error.message}`);
  if (result.status !== 0) {
    if (command === 'cargo') {
      console.error('[website] If the wasm32 target is missing: rustup target add wasm32-unknown-unknown');
    }
    console.error('[website] Install the matching CLI: cargo install wasm-bindgen-cli --version 0.2.131 --locked');
    process.exit(result.status ?? 1);
  }
}

// wasm-bindgen lives in $CARGO_HOME/bin, which is not always on PATH (e.g. mise-managed cargo).
function wasmBindgen() {
  const exe = process.platform === 'win32' ? 'wasm-bindgen.exe' : 'wasm-bindgen';
  const cargoHome = process.env.CARGO_HOME ?? join(homedir(), '.cargo');
  const local = join(cargoHome, 'bin', exe);
  if (existsSync(local)) return local;
  const probe = spawnSync(exe, ['--version'], { stdio: 'ignore' });
  return probe.status === 0 ? exe : null;
}

function build() {
  const profile = release ? 'release' : 'debug';
  console.log(`[website] cargo build -p rune-website --target wasm32-unknown-unknown (${profile})`);
  const cargoArgs = ['build', '-p', 'rune-website', '--target', 'wasm32-unknown-unknown'];
  if (release) cargoArgs.push('--release');
  run('cargo', cargoArgs);

  const wasm = join(root, 'target/wasm32-unknown-unknown', profile, 'rune_website.wasm');
  if (!existsSync(wasm)) fail(`wasm artifact not found: ${wasm}`);
  rmSync(outDir, { recursive: true, force: true });
  mkdirSync(outDir, { recursive: true });
  const bindgen = wasmBindgen();
  if (!bindgen) fail('wasm-bindgen CLI not found; install it with: cargo install wasm-bindgen-cli --version 0.2.131 --locked');
  console.log('[website] wasm-bindgen --target web');
  run(bindgen, ['--target', 'web', '--out-dir', outDir, '--out-name', 'app', wasm]);
  copyFileSync(template, join(outDir, 'index.html'));
  console.log(`[website] bundle written to ${outDir}`);
}

function serve() {
  if (!existsSync(join(outDir, 'index.html')) || !existsSync(join(outDir, 'app_bg.wasm'))) {
    fail('no web bundle found; run `node scripts/website.mjs` to build it first');
  }
  const server = createServer((req, res) => {
    try {
      const url = new URL(req.url ?? '/', `http://${host}:${port}`);
      let rel = decodeURIComponent(url.pathname);
      if (rel.endsWith('/')) rel += 'index.html';
      let file = resolve(outDir, `.${normalize(rel)}`);
      if (file !== outDir && !file.startsWith(outDir + sep)) {
        res.writeHead(403, { 'content-type': 'text/plain; charset=utf-8' });
        res.end('403 forbidden');
        return;
      }
      if (!existsSync(file) || !statSync(file).isFile()) {
        // SPA fallback: extension-less paths are client-side routes that render the same app.
        if (extname(rel) === '') {
          file = join(outDir, 'index.html');
        } else {
          res.writeHead(404, { 'content-type': 'text/plain; charset=utf-8' });
          res.end('404 not found');
          return;
        }
      }
      const body = readFileSync(file);
      res.writeHead(200, {
        'content-type': TYPES[extname(file).toLowerCase()] ?? 'application/octet-stream',
        'cache-control': 'no-cache',
        'content-length': body.length,
      });
      res.end(body);
    } catch (error) {
      res.writeHead(500, { 'content-type': 'text/plain; charset=utf-8' });
      res.end(`500 ${error instanceof Error ? error.message : 'error'}`);
    }
  });
  server.listen(port, host, () => {
    console.log(`Rune Components website: http://${host}:${port}/`);
    console.log('Ctrl+C to stop.');
  });
}

if (!serveOnly) build();
if (!buildOnly) serve();
