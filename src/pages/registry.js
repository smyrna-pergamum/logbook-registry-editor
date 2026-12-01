import { api } from '../api.js';
import { esc, icon, toast, dialog, panel, table, tag, empty, skeleton, kv } from '../ui.js';
import { live, go } from '../main.js';

export async function registry(root, params = {}) {
  root.innerHTML = `
    <div class="grid g2-1">
      <div id="regBrowse"></div>
      <div id="regEditor"></div>
    </div>`;

  const browse = root.querySelector('#regBrowse');
  const editor = root.querySelector('#regEditor');

  const HIVES = ['HKEY_CLASSES_ROOT', 'HKEY_CURRENT_USER', 'HKEY_LOCAL_MACHINE', 'HKEY_USERS', 'HKEY_CURRENT_CONFIG'];

  const paint = async (path) => {
    const data = await api.registryRead(path).catch((e) => ({ error: String(e) }));
    if (data?.error) {
      browse.innerHTML = `<div class="err"><div><b>Could not read ${esc(path)}</b><small>${esc(data.error)}</small></div></div>`;
      return;
    }
    const values = data.values || [];
    editor.innerHTML = panel('Value editor', `
      <div class="kv">${(data.subkeys || []).map((s) => `<div class="row"><dt>${esc(s)}</dt><dd><button class="btn ghost sm" data-go="registry" data-path="${esc(s)}">${icon('edit')}</button></dd></div>`).join('') || '<div class="faint">No subkeys reported for this hive level.</div>'}</div>`, { sub: esc(data.path) });
    browse.innerHTML = panel('Values', '<div id="regVals"></div>', { sub: esc(data.path), tools: `
      <button class="btn ghost sm" data-act="export">${icon('download')} Export .reg</button>
      <button class="btn ghost sm" data-act="import">${icon('file')} Import .reg</button>` });
    const tblHost = browse.querySelector('#regVals');
    const tbl = table(tblHost, {
      pageSize: 100,
      columns: [
        { key: 'name', label: 'Value name', render: (v) => `<span class="pname"><i class="pico">${esc((v.name || '?')[0].toUpperCase())}</i><b>${esc(v.name)}</b></span>` },
        { key: 'kind', label: 'Type', render: (v) => tag(v.kind) },
        { key: 'display', label: 'Value', render: (v) => `<span class="mono">${esc(v.display || v.data || '')}</span>` },
        { key: 'size', label: 'Size', align: 'r', render: (v) => String(v.size ?? 0) },
      ],
      rowActions: (v) => [
        { label: 'Edit value', icon: 'edit', run: () => editValue(data.path, v) },
        { label: 'Delete value', icon: 'trash', run: () => delValue(data.path, v) },
      ],
    });
    tbl.set(values);

    browse.querySelector('[data-act="export"]').onclick = async () => {
      const r = await api.registryRead(data.path);
      const text = `Windows Registry Editor Version 5.00\r\n\r\n[${r.path}]\r\n` + (r.values || []).map((v) => v.kind === '(delete)' ? `${v.name}=-` : `${v.name}="${v.data.replace(/"/g, '\\"')}"`).join('\r\n') + '\r\n';
      const a = document.createElement('a'); a.href = URL.createObjectURL(new Blob([text], { type: 'text/plain' })); a.download = `${r.path.replace(/[^a-zA-Z0-9]/gi, '_')}.reg`; a.click(); URL.revokeObjectURL(a.href);
    };
    browse.querySelector('[data-act="import"]').onclick = async () => {
      const text = await dialog({ title: 'Import .reg file', form: true, confirm: 'Parse', body: `<label class="field">Registry file content
        <textarea name="text" class="ctl" rows="8" placeholder="Windows Registry Editor Version 5.00&#10;[HKEY_...]&#10;&quot;Name&quot;=&quot;value&quot;"></textarea></label>` });
      if (!text) return;
      const r = await api.regImport(text.text || '');
      toast(r.ok ? `Parsed ${r.ops} operation(s)${r.errors?.length ? ` with ${r.errors.length} warning(s)` : ''}` : 'Import failed', r.ok ? 'good' : 'bad', 7000);
    };
  };

  const editValue = async (path, v) => {
    const ok = await dialog({
      title: `Edit ${v.kind} — ${v.name}`,
      form: true,
      confirm: 'Save value',
      impact: '<p>A .reg backup is created before the write. Changes outside HKEY_CURRENT_USER require an elevated session.</p>',
      body: `<label class="field">Value data
        <textarea name="data" class="ctl" rows="4">${esc(v.data || '')}</textarea></label>
        <label class="field">Type
        <select name="kind" class="ctl">
          <option value="REG_SZ">REG_SZ</option><option value="REG_EXPAND_SZ">REG_EXPAND_SZ</option><option value="REG_MULTI_SZ">REG_MULTI_SZ</option><option value="REG_DWORD">REG_DWORD</option><option value="REG_QWORD">REG_QWORD</option><option value="REG_BINARY">REG_BINARY</option>
        </select></label>`,
    });
    if (!ok) return;
    const r = await api.registryWrite(path, v.name, ok.kind || v.kind, ok.data ?? '', false);
    if (r?.ok) toast(r.message || 'Value saved', 'good', 6000); else toast((r && r.message) || 'Failed', 'bad', 8000);
  };
  const delValue = async (path, v) => {
    const ok = await dialog({ title: `Delete ${v.name}?`, danger: true, confirm: 'Delete', impact: '<p>A .reg backup is created before the delete.</p>', body: `<p>Delete the value <b>${esc(v.name)}</b> at <span class="mono">${esc(path)}</span>?</p>` });
    if (!ok) return;
    const r = await api.registryDelete(path, v.name);
    if (r?.ok) toast(r.message || 'Deleted', 'good', 6000); else toast((r && r.message) || 'Failed', 'bad', 8000);
  };

  await paint('HKEY_CURRENT_USER\\Software\\Logbook');

  return () => { live.on(() => {}); };
}

export async function backups(root, params = {}) {
  root.innerHTML = '<div id="bkList"></div>';
  const host = root.querySelector('#bkList');
  host.innerHTML = panel('Backups', '<div id="bkTbl"></div>', { sub: 'Automatic .reg backups before every write' });
  const tbl = table(host.querySelector('#bkTbl'), {
    pageSize: 50,
    columns: [
      { key: 'file', label: 'File', render: (b) => `<span class="mono">${esc(b.file)}</span>` },
      { key: 'size', label: 'Size', align: 'r', render: (b) => String(b.size || 0) },
      { key: 'ts', label: 'Created', render: (b) => new Date((b.ts || 0) * 1000).toLocaleString() },
    ],
    rowActions: (b) => [{ label: 'Restore', icon: 'refresh', run: () => api.registryRestore(b.file) }],
  });
  tbl.set(await api.registryBackups().catch(() => []));
  return () => { live.on(() => {}); };
}

export async function audit(root, params = {}) {
  root.innerHTML = '<div id="auList"></div>';
  const host = root.querySelector('#auList');
  host.innerHTML = panel('Activity log', '<div id="auTbl"></div>', { sub: 'Every change with arguments, result and elevation state' });
  const tbl = table(host.querySelector('#auTbl'), {
    pageSize: 50,
    columns: [
      { key: 'action', label: 'Action', render: (a) => tag(a.action) },
      { key: 'message', label: 'Message', render: (a) => esc(a.message) },
      { key: 'elevated', label: 'Elev', render: (a) => tag(a.elevated ? 'admin' : 'user') },
      { key: 'user', label: 'User', render: (a) => esc(a.user) },
    ],
  });
  tbl.set(await api.auditLog().catch(() => []));
  return () => { live.on(() => {}); };
}
