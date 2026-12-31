#!/usr/bin/env node
// Headless interaction regression runner for the gallery.
// Usage: node examples/gallery/check.mjs [--bin path/to/rune-gallery(.exe)]
// Exits non-zero when a script fails to run or an assertion does not hold.

import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, '../..');
const scriptsDir = join(here, 'scripts');
const snapsDir = join(root, 'target/snaps');
mkdirSync(snapsDir, { recursive: true });

const binArg = process.argv.indexOf('--bin');
const bin = binArg > 0 ? process.argv[binArg + 1] : join(root, 'target/debug', process.platform === 'win32' ? 'rune-gallery.exe' : 'rune-gallery');
if (!existsSync(bin)) {
  console.error(`gallery binary not found: ${bin}\nRun: cargo build -p rune-gallery`);
  process.exit(2);
}

function runScript(scene, script) {
  const scriptPath = join(scriptsDir, script);
  const treePath = join(snapsDir, `check-${script}.json`);
  rmSync(treePath, { force: true });
  try {
    execFileSync(bin, ['--scene', scene, '--script', scriptPath, '--tree', treePath], { stdio: 'pipe' });
  } catch (error) {
    const stderr = String(error.stderr ?? '');
    const line = stderr.split('\n').find((l) => l.startsWith('script:')) ?? stderr.split('\n').slice(-3).join(' ');
    throw new Error(`script failed to run: ${line.trim()}`);
  }
  return JSON.parse(readFileSync(treePath, 'utf8'));
}

const texts = (tree, re) => tree.elements.filter((e) => typeof e.text === 'string' && re.test(e.text)).map((e) => e.text);
const byKey = (tree, key) => tree.elements.find((e) => e.key === key);
const hasKey = (tree, key) => tree.elements.some((e) => e.key === key);
const keyPrefix = (tree, prefix) => tree.elements.filter((e) => typeof e.key === 'string' && e.key.startsWith(prefix));

function expect(condition, message) {
  if (!condition) throw new Error(message);
}

const cases = [
  {
    scene: 'actions',
    script: 'actions.json',
    check(tree) {
      expect(texts(tree, /Primary clicked 1 times/).length === 1, 'primary button press increments counter');
      expect(texts(tree, /Selected index 1/).length === 1, 'segmented control picks index 1');
      expect(texts(tree, /Documentation clicked 1 times/).length === 1, 'link press increments counter');
      expect(texts(tree, /2 of 3 active/).length === 1, 'toggle group toggles Italic on');
    },
  },
  {
    scene: 'inputs',
    script: 'inputs.json',
    check(tree) {
      expect(texts(tree, /Value: "slider"/).length === 1, 'text input types, clears and types again');
      expect(hasKey(tree, 'checkbox-1-engineering'), 'checkbox group renders its options');
      expect(byKey(tree, 'radio-pro')?.role === 'radio', 'radio option keeps radio role');
    },
  },
  {
    scene: 'selects',
    script: 'selects.json',
    check(tree) {
      expect(texts(tree, /Selected: —/).length === 1, 'select clear button clears the chosen value');
      expect(texts(tree, /Selected: none/).length === 1, 'multi-select clear-all empties the selection');
      expect(texts(tree, /Chosen city: Tokyo/).length === 1, 'combobox filters and chooses Tokyo');
      expect(!hasKey(tree, 'role-select-content') && !hasKey(tree, 'lang-select-content') && !hasKey(tree, 'city-combo-content'), 'popups close after choosing');
    },
  },
  {
    scene: 'forms',
    script: 'form-errors.json',
    check(tree) {
      expect(texts(tree, /This field is required\./).length === 3, 'three required fields report errors');
      expect(texts(tree, /3 fields need attention\./).length === 1, 'form shows an error summary');
      expect(!hasKey(tree, 'form-success'), 'invalid submit does not succeed');
    },
  },
  {
    scene: 'forms',
    script: 'form-fill.json',
    check(tree) {
      expect(hasKey(tree, 'form-success'), 'valid submit shows the success alert');
      expect(texts(tree, /need attention|This field is required\./).length === 0, 'no errors remain after a valid submit');
      expect(hasKey(tree, 'toast-workspace-created'), 'valid submit raises a success toast');
    },
  },
  {
    scene: 'forms',
    script: 'form-widgets.json',
    check(tree) {
      expect(hasKey(tree, 'invites-row-0') && !hasKey(tree, 'invites-row-1'), 'form list adds a row and removes it again');
      const trigger = byKey(tree, 'form-role-trigger');
      expect(trigger, 'form select trigger exists');
      const label = tree.elements.filter((e) => e.path?.startsWith(`${trigger.path}/`) && e.text).map((e) => e.text).join(' ');
      expect(label.includes('Engineering'), `form select shows Engineering (got "${label}")`);
      expect(!hasKey(tree, 'form-summary'), 'reset clears the form error summary');
    },
  },
  {
    scene: 'overlays',
    script: 'overlay-dialog.json',
    check(tree) {
      expect(texts(tree, /Last action: Dialog confirmed/).length === 1, 'dialog confirm updates the app state');
      expect(hasKey(tree, 'toast-workspace-created'), 'dialog confirm raises a toast');
      expect(!hasKey(tree, 'create-workspace-dialog'), 'dialog closes after confirming');
    },
  },
  {
    scene: 'overlays',
    script: 'overlay-popover.json',
    check(tree) {
      expect(texts(tree, /Last action: Filters applied/).length === 1, 'popover apply button updates the app state');
      expect(!hasKey(tree, 'filters-popover-content'), 'popover closes after applying');
    },
  },
  {
    scene: 'overlays',
    script: 'overlay-dropdown.json',
    check(tree) {
      expect(texts(tree, /Last action: Menu: rename/).length === 1, 'dropdown item press runs its action');
      expect(!hasKey(tree, 'workspace-menu-content'), 'dropdown closes after choosing an item');
    },
  },
  {
    scene: 'navigation',
    script: 'navigation.json',
    check(tree) {
      expect(texts(tree, /6 rows · 1 selected/).length === 1, 'table row selection updates the status line');
      expect(texts(tree, /Overview of the workspace/).length === 1, 'closed settings tab falls back to overview');
      expect(!hasKey(tree, 'restore-tabs'), 'restore-tabs removes itself once tabs are restored');
      const rows = keyPrefix(tree, 'members-table-row-').sort((a, b) => a.rect[1] - b.rect[1]).map((e) => e.key.replace('members-table-row-', ''));
      expect(rows[0] === 'sofia' && rows[rows.length - 1] === 'maya', `table sorts by commits ascending (got ${rows.join(', ')})`);
      expect(byKey(tree, 'faq-accordion-header-returns')?.expanded === true, 'accordion item expands on press');
    },
  },
  {
    scene: 'navigation',
    script: 'tabs-variants.json',
    check(tree) {
      expect(texts(tree, /Draft notes for notes-1 appear here/).length === 1, 'add creates and selects a new tab in the chosen variant and placement');
      expect(hasKey(tree, 'workspace-tab-notes-1') && hasKey(tree, 'workspace-close-notes-1'), 'new tab keeps its tab and close keys');
      expect(hasKey(tree, 'tab-placement-segment-2'), 'placement picker stays available for non-segment variants');
    },
  },
  {
    scene: 'display',
    script: 'display-additions.json',
    check(tree) {
      expect(texts(tree, /¥12,700/).length === 1, 'number animation bumps by 250 from 12,450');
      expect(texts(tree, /00:01:(29|30)/).length === 1, 'countdown restart arms a 90 second countdown');
      expect(hasKey(tree, 'ellipsis-single') && hasKey(tree, 'equation-display') && hasKey(tree, 'gallery-feed-scroll'), 'typography, equation and infinite scroll panels render');
    },
  },
  {
    scene: 'selects',
    script: 'popselect.json',
    check(tree) {
      expect(texts(tree, /Sort: popular/).length === 1, 'popselect chooses an option and updates the readout');
      expect(!hasKey(tree, 'sort-popselect-option-popular'), 'popselect panel closes after choosing');
    },
  },
  {
    scene: 'inputs-extra',
    script: 'transfer.json',
    check(tree) {
      expect(hasKey(tree, 'reviewers-right-item-maya'), 'transfer moves the checked item to the right pane');
      expect(!hasKey(tree, 'reviewers-left-item-maya'), 'moved item leaves the left pane');
      expect(byKey(tree, 'reviewers-left-count')?.text === '0/2', 'left pane count resets after moving');
    },
  },
  {
    scene: 'inputs-extra',
    script: 'month-field.json',
    check(tree) {
      expect(texts(tree, /Selected: 2026-06/).length === 1, 'month field opens, picks June and updates the summary');
      expect(!hasKey(tree, 'month-field-cal-month-picker'), 'month field popover closes after picking');
    },
  },
  {
    scene: 'feedback',
    script: 'palette.json',
    check(tree) {
      expect(texts(tree, /Palette choice: save/).length === 1, 'command palette runs the chosen command');
      expect(texts(tree, /Command: save/).length === 1, 'running a command raises a toast');
      expect(!hasKey(tree, 'palette-panel'), 'command palette closes after running');
    },
  },
  {
    scene: 'feedback',
    script: 'feedback.json',
    check(tree) {
      expect(texts(tree, /Last action: Filters applied/).length === 1, 'confirm dialog and drawer actions update app state');
      expect(!hasKey(tree, 'remove-member-panel'), 'confirm dialog closes after confirming');
    },
  },
  {
    scene: 'layout',
    script: 'table-advanced.json',
    check(tree) {
      expect(texts(tree, /5–6 of 6/).length === 1, 'advanced table paginates after sorting');
      expect(hasKey(tree, 'team-table-row-maya') && hasKey(tree, 'team-table-row-arjun'), 'second page holds the highest commit counts');
      expect(!hasKey(tree, 'team-table-row-sofia'), 'first page rows are replaced when paging');
    },
  },
  {
    scene: 'display-extra',
    script: 'data-grid.json',
    check(tree) {
      const host = byKey(tree, 'members-grid-columns-panel-host');
      expect(host && host.rect[3] < 1, 'column settings panel opens, toggles a column and collapses again');
      expect(hasKey(tree, 'members-grid-column-commits'), 'column settings panel lists the toggleable columns');
      expect(!hasKey(tree, 'members-grid-sort-commits'), 'hiding Commits removes its header');
      expect(texts(tree, /Maya Chen Jr\./).length === 1, 'Enter commits the inline name edit');
      expect(texts(tree, /Design lead/).length === 1, 'Tab commits the inline role edit');
      expect(texts(tree, /Design systems/).length === 0, 'Escape discards the cancelled team edit');
      const role = byKey(tree, 'members-grid-edit-maya-role');
      const name = byKey(tree, 'members-grid-sort-name');
      expect(
        role && name && Math.abs(role.rect[0] - name.rect[0] - 232) <= 2,
        'column resize commits, double-click resets and a second drag applies',
      );
    },
  },
];

let failed = 0;
for (const testCase of cases) {
  try {
    const tree = runScript(testCase.scene, testCase.script);
    testCase.check(tree);
    console.log(`PASS  ${testCase.scene.padEnd(10)} ${testCase.script}`);
  } catch (error) {
    failed += 1;
    console.log(`FAIL  ${testCase.scene.padEnd(10)} ${testCase.script}\n      ${error.message}`);
  }
}
console.log(`\n${cases.length - failed}/${cases.length} gallery scripts passed`);
process.exit(failed === 0 ? 0 : 1);
