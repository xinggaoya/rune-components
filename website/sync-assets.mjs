#!/usr/bin/env node
// Copies the curated gallery snapshots from target/snaps into website/assets.
// Usage: node website/sync-assets.mjs   (run from the repository root)

import { copyFileSync, existsSync, mkdirSync, statSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const snaps = resolve(here, '../target/snaps');
const assets = join(here, 'assets');
mkdirSync(assets, { recursive: true });

/** Snapshot file stem → file kept in website/assets. */
export const SNAPSHOTS = [
  'overview-dark',
  'overview-light',
  'actions',
  'inputs',
  'selects-open',
  'selects-multi-open',
  'selects-combo-open',
  'forms',
  'forms-light',
  'display',
  'navigation',
  'overlays-dialog',
  'overlays-dropdown',
  'overlays-popover',
  'overlays-toast',
  'primitives',
  'inputs-extra',
  'display-extra',
  'feedback',
  'layout',
  'advanced',
];

let copied = 0;
const missing = [];
for (const name of SNAPSHOTS) {
  const from = join(snaps, `${name}.png`);
  if (!existsSync(from)) {
    missing.push(name);
    continue;
  }
  const to = join(assets, `${name}.png`);
  copyFileSync(from, to);
  copied += 1;
  console.log(`synced  assets/${name}.png  (${(statSync(to).size / 1024).toFixed(0)} KB)`);
}
if (missing.length > 0) {
  console.error(`\nmissing snapshots in target/snaps: ${missing.join(', ')}`);
  console.error('render them first, e.g. ./target/debug/rune-gallery --scene overview-dark --snap target/snaps/overview-dark.png');
  process.exit(1);
}
console.log(`\n${copied} snapshots synced to website/assets/`);
