import { api, appInfo, isTauri, guarded, errText, exportFile } from '../api.js';
import { esc, icon, toast, dialog, drawer, panel, table, tag, empty, date } from '../ui.js';

const HIVES = [['HKEY_CLASSES_ROOT', 'HKCR'], ['HKEY_CURRENT_USER', 'HKCU'], ['HKEY_LOCAL_MACHINE', 'HKLM'], ['HKEY_USERS', 'HKU'], ['HKEY_CURRENT_CONFIG', 'HKCC']];
const KINDS = ['REG_SZ', 'REG_EXPAND_SZ', 'REG_MULTI_SZ', 'REG_DWORD', 'REG_QWORD', 'REG_BINARY'];
const HINT = {
  REG_SZ: 'Text.',
  REG_EXPAND_SZ: 'Text with %VARIABLES% that Windows expands.',
  REG_MULTI_SZ: 'One string per line; empty lines are not allowed.',
  REG_DWORD: 'Unsigned 32-bit number, decimal or 0x hex (0 – 4294967295).',
  REG_QWORD: 'Unsigned 64-bit number, decimal or 0x hex.',
  REG_BINARY: 'Hex bytes, e.g. "de ad be ef".',
};
const vname = (n) => (n ? n : '(Default)');
const parentOf = (p) => (p.includes('\\') ? p.slice(0, p.lastIndexOf('\\')) : null);

/** Open a local .reg file (UTF-16LE with BOM as regedit writes it, or UTF-8) and show it read-only. */
export function openRegFile() {
  const input = document.createElement('input');
  input.type = 'file';
  input.accept = '.reg,text/plain';
  input.onchange = async () => {
    const f = input.files?.[0];
    if (!f) return;
    if (f.size > 32 * 1024 * 1024) { toast('File is larger than 32 MB', 'bad'); return; }
    const buf = new Uint8Array(await f.arrayBuffer());
    const text = buf[0] === 0xff && buf[1] === 0xfe ? new TextDecoder('utf-16le').decode(buf.subarray(2)) : new TextDecoder('utf-8').decode(buf);
    try {
      showRegFile(f.name, await api.regImport(text));
    } catch (e) { toast(errText(e), 'bad', 9000); }
  };
  input.click();
}

function showRegFile(name, r) {
  const keys = r.keys || [];
  const errs = r.errors || [];
  const html = `
    <div class="callout">${icon('info')}<div><b>Read-only offline view</b><small>Nothing from this file is written to the registry. ${r.legacy ? 'Format: REGEDIT4 (legacy).' : 'Format: Version 5.00.'} ${keys.length} key operation(s).</small></div></div>
    ${errs.length ? `<h4>Problems (${errs.length})</h4><div class="list">${errs.map((e) => `<div class="li"><b>Line ${esc(e.line)}</b><small>${esc(e.message)}</small></div>`).join('')}</div>` : ''}
    ${keys.map((k) => `<h4 class="mono">${k.deleted ? '<span class="bad-t">DELETE KEY</span> ' : ''}${esc(k.path)}</h4>
      ${k.values.length ? `<dl class="kv">${k.values.map((v) => `<dt class="mono">${esc(vname(v.name))}</dt><dd>${tag(v.kind, v.kind === '(delete)' ? 'bad' : 'info')} <span class="mono">${esc(v.display)}</span></dd>`).join('')}</dl>` : '<div class="faint small">No values</div>'}`).join('')}`;
  drawer(name, html, { sub: '.reg file', wide: true });
}

export async function registry(root, params = {}) {
  if (isTauri && !appInfo.registry) return unsupported(root);

  let path = params.path || sessionStorage.getItem('lb-path') || 'HKEY_CURRENT_USER\\Software';
  root.innerHTML = `
    <div class="toolbar-row">
      <form class="path-input grow" id="pathForm">${icon('folder')}<input id="pathBox" spellcheck="false" autocomplete="off" aria-label="Registry path" /><button class="btn ghost sm" type="submit">Go</button></form>
      <button class="btn sm" id="upBtn" title="Parent key">↑ Up</button>
      <div class="chips">${HIVES.map(([h, s]) => `<button class="btn ghost sm" data-hive="${h}" title="${h}">${s}</button>`).join('')}</div>
    </div>
    <div id="regNote"></div>
    <div class="grid g-1-2">
      <div id="regKeys"></div>
      <div id="regVals"></div>
    </div>`;
  const $r = (s) => root.querySelector(s);
  const keysHost = $r('#regKeys');
  const valsHost = $r('#regVals');
  let current = null;

  valsHost.innerHTML = panel('Values', '<div id="valTbl"></div>', {
    sub: '<span id="valSub"></span>',
    tools: `<button class="btn ghost sm" data-act="new">${icon('plus')} New value</button>
      <button class="btn ghost sm" data-act="export">${icon('download')} Export .reg</button>
      <button class="btn ghost sm" data-act="open">${icon('file')} Open .reg file</button>`,
  });
  const tbl = table(valsHost.querySelector('#valTbl'), {
    pageSize: 300,
    exportName: 'registry-values',
    emptyText: 'This key has no values',
    columns: [
      { key: 'name', label: 'Name', render: (v) => `<span class="pname"><i class="pico">${v.name ? esc(v.name[0].toUpperCase()) : '@'}</i><b>${esc(vname(v.name))}</b></span>` },
      { key: 'kind', label: 'Type', render: (v) => tag(v.kind, 'info') },
      { key: 'display', label: 'Data', render: (v) => `<span class="mono">${esc(v.display)}</span>` },
      { key: 'size', label: 'Bytes', align: 'r', render: (v) => String(v.size ?? 0) },
    ],
    rowActions: (v) => [
      { label: 'Modify…', icon: 'edit', run: () => editValue(v) },
      { label: 'Copy data', icon: 'copy', run: () => navigator.clipboard?.writeText(v.data ?? '').then(() => toast('Copied', 'good')) },
      '-',
      { label: 'Delete…', icon: 'trash', danger: true, run: () => delValue(v) },
    ],
    onRow: (v) => editValue(v),
  });

  const paint = async (p) => {
    $r('#pathBox').value = p;
    keysHost.innerHTML = panel('Keys', '<div class="page-loading"><i></i><i></i><i></i></div>');
    let data;
    try {
      data = await api.registryRead(p);
    } catch (e) {
      keysHost.innerHTML = panel('Keys', `<div class="err"><div><b>Could not open ${esc(p)}</b><br><small>${esc(errText(e))}</small></div></div>`);
      $r('#regNote').innerHTML = '';
      current = null; tbl.set([]); $r('#valSub').textContent = '';
      return;
    }
    current = data; path = data.path;
    sessionStorage.setItem('lb-path', path);
    $r('#pathBox').value = path;
    $r('#upBtn').disabled = !parentOf(path);
    $r('#valSub').textContent = path;
    const notes = [];
    if (data.blocked) notes.push(`<div class="callout bad">${icon('shield')}<div><b>Protected area</b><small>${esc(data.message)}</small></div></div>`);
    if (data.critical) notes.push(`<div class="callout warn">${icon('alert')}<div><b>System-critical area</b><small>Changes here can stop Windows from booting or signing in. Every change needs an extra confirmation and is backed up first.</small></div></div>`);
    if (data.needsAdmin && !appInfo.elevated && !data.blocked) notes.push(`<div class="callout">${icon('info')}<div><b>Read-only without administrator rights</b><small>Changes outside HKEY_CURRENT_USER need an elevated session (UAC restart from the sidebar).</small></div></div>`);
    if (data.errors?.length) notes.push(`<div class="callout warn">${icon('alert')}<div><b>${data.errors.length} entr${data.errors.length === 1 ? 'y' : 'ies'} could not be read</b><small>${data.errors.map(esc).join(' · ')}</small></div></div>`);
    $r('#regNote').innerHTML = notes.join('');
    const subs = data.subkeys || [];
    keysHost.innerHTML = panel('Keys', subs.length
      ? `<div class="list">${subs.map((s, i) => `<button class="btn ghost sm full" style="justify-content:flex-start" data-sub="${i}">${icon('folder')}<span class="mono">${esc(s)}</span></button>`).join('')}</div>`
      : empty('No subkeys', data.blocked ? 'Protected area' : ''), { sub: `${subs.length} subkey(s)` });
    keysHost.querySelectorAll('[data-sub]').forEach((b) => (b.onclick = () => paint(`${path}\\${subs[+b.dataset.sub]}`)));
    tbl.set(data.values || []);
    valsHost.querySelector('[data-act="new"]').disabled = !!data.blocked;
    valsHost.querySelector('[data-act="export"]').disabled = !!data.blocked;
  };

  const valueDialog = (v) => dialog({
    title: v ? `Modify ${vname(v.name)}` : `New value in ${path.split('\\').pop()}`,
    form: true,
    confirm: v ? 'Save value' : 'Create value',
    impact: `<p>A .reg backup of the current state is written before the change${current?.critical ? '. This is a <b>system-critical</b> area' : ''}. Changes outside HKEY_CURRENT_USER need administrator rights.</p>`,
    body: `<label class="field"><span>Name (leave empty for the default value)</span><input name="name" spellcheck="false" value="${esc(v ? v.name : '')}" ${v ? 'readonly' : ''} /></label>
      <label class="field"><span>Type</span><select name="kind">${KINDS.map((k) => `<option ${k === (v?.kind || 'REG_SZ') ? 'selected' : ''}>${k}</option>`).join('')}</select></label>
      <label class="field"><span>Data — <i class="faint" id="kindHint">${esc(HINT[v?.kind] || HINT.REG_SZ)}</i></span><textarea name="data" rows="5" spellcheck="false">${esc(v ? v.data : '')}</textarea></label>`,
  });

  const save = async (name, kind, data) => {
    const r = await guarded((cc) => api.registryWrite(path, name, kind, data, cc), `${path}\\${vname(name)} = ${kind}`);
    if (r) { toast(`${r.message} · backup ${r.backup}`, 'good', 6000); paint(path); }
  };

  const editValue = async (v) => {
    if (current?.blocked) return;
    if (v && !KINDS.includes(v.kind)) { toast(`${v.kind} values can be viewed and exported but not edited here`, 'warn', 6000); return; }
    const pending = valueDialog(v);
    const sel = document.querySelector('#modal select[name="kind"]');
    if (sel) sel.onchange = () => { document.querySelector('#kindHint').textContent = HINT[sel.value] || ''; };
    const r = await pending;
    if (!r) return;
    if (v && r.kind !== v.kind) {
      const ok = await dialog({ title: 'Change the value type?', danger: true, confirm: `Change to ${r.kind}`, body: `<p><b>${esc(vname(v.name))}</b> is ${esc(v.kind)}. Programs that read it may expect the old type.</p>` });
      if (!ok) return;
    }
    await save(v ? v.name : r.name, r.kind, r.data ?? '');
  };

  const delValue = async (v) => {
    const ok = await dialog({ title: `Delete ${vname(v.name)}?`, danger: true, confirm: 'Delete value', impact: '<p>A .reg backup is written first; restore it from the Backups page.</p>', body: `<p>Delete <b>${esc(vname(v.name))}</b> (${esc(v.kind)}) from <span class="mono">${esc(path)}</span>?</p>` });
    if (!ok) return;
    const r = await guarded((cc) => api.registryDelete(path, v.name, cc), `Delete ${path}\\${vname(v.name)}`);
    if (r) { toast(`${r.message} · backup ${r.backup}`, 'good', 6000); paint(path); }
  };

  valsHost.querySelector('[data-act="new"]').onclick = () => editValue(null);
  valsHost.querySelector('[data-act="open"]').onclick = openRegFile;
  valsHost.querySelector('[data-act="export"]').onclick = async () => {
    try {
      const text = await api.registryExport(path);
      // regedit accepts UTF-8 with BOM as well as UTF-16LE; UTF-8 stays readable in diffs.
      await exportFile(`${path.replace(/[^a-zA-Z0-9]+/g, '_').slice(0, 100)}.reg`, '﻿' + text);
    } catch (e) { toast(errText(e), 'bad', 8000); }
  };
  $r('#pathForm').onsubmit = (e) => { e.preventDefault(); paint($r('#pathBox').value.trim()); };
  $r('#upBtn').onclick = () => { const p = parentOf(path); if (p) paint(p); };
  root.querySelectorAll('[data-hive]').forEach((b) => (b.onclick = () => paint(b.dataset.hive)));

  await paint(path);
}

/** Linux / macOS: no Windows Registry. Say so plainly and offer the offline .reg viewer. */
function unsupported(root) {
  root.innerHTML = `
    <div class="callout warn">${icon('alert')}<div><b>Windows Registry: N/A on ${esc(appInfo.platform)}</b><small>The registry only exists on Windows. Logbook does not simulate it here. You can still open exported .reg files read-only, and browse earlier backups and the activity log.</small></div></div>
    ${panel('Offline .reg viewer', `<p class="muted">Opens “Windows Registry Editor Version 5.00” and REGEDIT4 files (UTF-16LE or UTF-8), decodes every value type and lists problems by line. Nothing is written anywhere.</p><button class="btn primary" id="openReg">${icon('file')} Open .reg file</button>`)}`;
  root.querySelector('#openReg').onclick = openRegFile;
}

export async function backups(root) {
  root.innerHTML = '<div id="bkList"></div>';
  const host = root.querySelector('#bkList');
  host.innerHTML = panel('Backups', '<div id="bkTbl"></div>', { sub: 'A .reg file with the previous state is written before every change; restoring one first backs up the current state again.' });
  const restore = async (b) => {
    if (!appInfo.registry) { toast('Restore needs the Windows Registry (N/A on this platform)', 'warn', 6000); return; }
    const ok = await dialog({ title: `Restore ${b.file}?`, confirm: 'Restore', body: '<p>The values in this backup are written back to the registry. The current state is backed up first, so this can be undone.</p>' });
    if (!ok) return;
    const r = await guarded((cc) => api.registryRestore(b.file, cc), `Restore ${b.file}`);
    if (r) { toast(r.message, 'good', 7000); load(); }
  };
  const preview = async (b) => {
    try { drawer(b.file, `<pre class="mono" style="white-space:pre-wrap">${esc(await api.backupText(b.file))}</pre>`, { sub: 'Backup content', wide: true }); } catch (e) { toast(errText(e), 'bad'); }
  };
  const tbl = table(host.querySelector('#bkTbl'), {
    pageSize: 100,
    sort: 2, dir: -1,
    emptyText: 'No backups yet',
    columns: [
      { key: 'file', label: 'File', render: (b) => `<span class="mono">${esc(b.file)}</span>` },
      { key: 'size', label: 'Bytes', align: 'r', render: (b) => String(b.size || 0) },
      { key: 'ts', label: 'Created', render: (b) => date(b.ts) },
    ],
    rowActions: (b) => [
      { label: 'View content', icon: 'file', run: () => preview(b) },
      { label: 'Restore…', icon: 'refresh', run: () => restore(b), disabled: !appInfo.registry },
    ],
    onRow: preview,
  });
  const load = async () => tbl.set(await api.registryBackups().catch((e) => { toast(errText(e), 'bad'); return []; }));
  await load();
}

export async function audit(root) {
  root.innerHTML = '<div id="auList"></div>';
  const host = root.querySelector('#auList');
  host.innerHTML = panel('Activity log', '<div id="auTbl"></div>', { sub: 'Every change attempt with arguments, result and elevation state (data truncated to 120 characters).' });
  const tbl = table(host.querySelector('#auTbl'), {
    pageSize: 100,
    exportName: 'logbook-activity',
    emptyText: 'No activity yet',
    columns: [
      { key: 'ts', label: 'Time', render: (a) => date(a.ts) },
      { key: 'action', label: 'Action', render: (a) => tag(a.action, 'info') },
      { key: 'ok', label: 'Result', render: (a) => tag(a.ok ? 'ok' : 'failed') },
      { key: 'message', label: 'Message', render: (a) => esc(a.message) },
      { key: 'elevated', label: 'Rights', render: (a) => tag(a.elevated ? 'admin' : 'user', a.elevated ? 'warn' : 'muted') },
      { key: 'user', label: 'User', render: (a) => esc(a.user) },
    ],
  });
  tbl.set(await api.auditLog().catch((e) => { toast(errText(e), 'bad'); return []; }));
}
