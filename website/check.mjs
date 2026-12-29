#!/usr/bin/env node
// Static checks for the official website: links, anchors, assets, page chrome and catalog consistency.
// Usage: node website/check.mjs   (run from the repository root or anywhere)

import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { dirname, join, relative, resolve, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(here, '..');
const PAGES = ['index.html', 'components.html', 'guide.html', 'maintenance.html'];
const SNAPSHOTS = [
  'overview-dark', 'overview-light', 'actions', 'inputs', 'selects-open', 'selects-multi-open',
  'selects-combo-open', 'forms', 'forms-light', 'display', 'navigation', 'overlays-dialog',
  'overlays-dropdown', 'overlays-popover', 'overlays-toast', 'primitives',
  'inputs-extra', 'display-extra', 'feedback', 'layout', 'advanced',
];

const problems = [];
const fail = (message) => problems.push(message);
const read = (file) => readFileSync(join(here, file), 'utf8');

// 1. Page chrome and shared assets.
for (const page of PAGES) {
  if (!existsSync(join(here, page))) {
    fail(`${page}: missing`);
    continue;
  }
  const html = read(page);
  for (const needle of ['href="styles.css"', 'src="site.js"', 'id="theme-toggle"', 'id="nav-links"', 'data-year']) {
    if (!html.includes(needle)) fail(`${page}: missing shared chrome "${needle}"`);
  }
  if (!html.includes('aria-current="page"')) fail(`${page}: no nav link marked aria-current="page"`);
  for (const m of html.matchAll(/data-page="([a-z]+)"/g)) {
    if (!page.startsWith(m[1])) fail(`${page}: data-page="${m[1]}" does not match file name`);
  }
}

// 2. Catalog data: parse the JS manifest without executing it.
const catalogSource = read('data/components.js');
const metaMatch = catalogSource.match(/window\.RC_META\s*=\s*\{([^}]+)\}/);
const meta = {};
if (metaMatch) {
  for (const pair of metaMatch[1].split(',')) {
    const [key, value] = pair.split(':').map((s) => s.trim());
    if (key) meta[key] = value.replace(/^['"]|['"]$/g, '');
  }
} else {
  fail('data/components.js: missing window.RC_META');
}
const categories = [];
let current = null;
let itemCount = 0;
for (const line of catalogSource.split('\n')) {
  const cat = line.match(/^\s{2}\{\s*$/);
  const idMatch = line.match(/^\s{4}id:\s*'([a-z-]+)',\s*$/);
  if (idMatch) {
    current = { id: idMatch[1], items: [] };
    categories.push(current);
    continue;
  }
  const item = line.match(/^\s{6}\{\s*name:\s*'([^']+)',\s*status:\s*'([^']+)'/);
  if (item && current) {
    current.items.push({ name: item[1], status: item[2] });
    itemCount += 1;
  }
}
if (categories.length !== Number(meta.categories)) fail(`catalog: found ${categories.length} categories, meta says ${meta.categories}`);
if (itemCount !== Number(meta.total)) fail(`catalog: found ${itemCount} items, meta says ${meta.total}`);
for (const cat of categories) {
  if (cat.items.length === 0) fail(`catalog: category "${cat.id}" has no items`);
  for (const item of cat.items) {
    if (!['stable', 'partial'].includes(item.status)) fail(`catalog: ${item.name} has unknown status "${item.status}"`);
  }
}
const knownIds = new Set(categories.map((c) => c.id));

// 3. Internal links and anchors.
const idsByFile = {};
for (const page of PAGES) {
  const html = existsSync(join(here, page)) ? read(page) : '';
  idsByFile[page] = new Set(Array.from(html.matchAll(/\sid="([^"]+)"/g), (m) => m[1]));
}
idsByFile['components.html'] = new Set([...idsByFile['components.html'], ...knownIds]);
idsByFile['guide.html'] = new Set([...idsByFile['guide.html'], ...knownIds]);

for (const page of PAGES) {
  if (!existsSync(join(here, page))) continue;
  const html = read(page);
  for (const m of html.matchAll(/(?:href|src)="([^"]+)"/g)) {
    const raw = m[1];
    if (/^(https?:|mailto:|data:|javascript:)/.test(raw)) continue;
    const [pathPart, fragment] = raw.split('#');
    const target = pathPart === '' ? page : pathPart;
    const abs = resolve(here, target);
    if (!abs.startsWith(here + sep)) {
      fail(`${page}: link escapes the website root: ${raw}`);
      continue;
    }
    if (!existsSync(abs)) {
      fail(`${page}: broken link "${raw}" (missing ${relative(here, abs)})`);
      continue;
    }
    if (fragment && PAGES.includes(target) && !idsByFile[target]?.has(fragment)) {
      fail(`${page}: anchor "${raw}" not found in ${target}`);
    }
  }
}

// 4. Sidebar anchors on docs pages.
for (const page of ['guide.html', 'maintenance.html']) {
  const html = read(page);
  const sidebar = html.match(/<aside class="sidebar"[\s\S]*?<\/aside>/);
  if (!sidebar) {
    fail(`${page}: missing sidebar`);
    continue;
  }
  for (const m of sidebar[0].matchAll(/href="#([^"]+)"/g)) {
    if (!idsByFile[page].has(m[1])) fail(`${page}: sidebar anchor "#${m[1]}" has no matching id`);
  }
}

// 5. Assets required by the site.
for (const name of SNAPSHOTS) {
  if (!existsSync(join(here, 'assets', `${name}.png`))) fail(`assets/${name}.png missing (run: node website/sync-assets.mjs)`);
}
for (const page of PAGES) {
  const html = existsSync(join(here, page)) ? read(page) : '';
  for (const m of html.matchAll(/src="assets\/([^"]+)"/g)) {
    if (!SNAPSHOTS.includes(m[1].replace(/\.png$/, ''))) fail(`${page}: references assets/${m[1]} which is not in the sync whitelist`);
  }
}
const extraAssets = existsSync(join(here, 'assets'))
  ? readdirSync(join(here, 'assets')).filter((f) => f.endsWith('.png') && !SNAPSHOTS.includes(f.replace(/\.png$/, '')))
  : [];
for (const extra of extraAssets) fail(`assets/${extra} is not listed in sync-assets.mjs`);

// 6. Version and catalog consistency with README / CHANGELOG.
const readme = readFileSync(join(repoRoot, 'README.md'), 'utf8');
const changelog = readFileSync(join(repoRoot, 'CHANGELOG.md'), 'utf8');
const version = meta.version ?? '';
for (const page of PAGES) {
  const html = existsSync(join(here, page)) ? read(page) : '';
  if (!html.includes(`v${version}`)) fail(`${page}: version pill does not mention v${version}`);
}
if (!changelog.includes(`[${version}]`)) fail(`CHANGELOG.md: no section for [${version}]`);
const readmePlain = readme.replace(/[`*]/g, '');
for (const cat of categories) {
  for (const item of cat.items) {
    const primary = item.name.split(' / ')[0].replace(/\(.*\)/, '').trim();
    if (!readmePlain.includes(primary)) fail(`README.md does not mention "${primary}" (from catalog "${item.name}")`);
  }
}

if (problems.length > 0) {
  console.error(`website check failed (${problems.length}):`);
  for (const p of problems) console.error(`  - ${p}`);
  process.exit(1);
}
console.log(`website check passed: ${PAGES.length} pages, ${categories.length} categories, ${itemCount} catalog items, ${SNAPSHOTS.length} assets, version v${version}`);
