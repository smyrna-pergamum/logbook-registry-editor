// Backend bridge. Inside the desktop app every call goes to Rust via Tauri IPC.
// In a plain browser (npm run dev) a clearly labelled demo dataset is used instead.
import { demo } from './demo.js';
import { dialog, toast, esc } from './ui.js';

export const isTauri = typeof window !== 'undefined' && !!window.__TAURI_INTERNALS__;
let _invoke;
async function invoke(cmd, args) {
  if (!_invoke) _invoke = (await import('@tauri-apps/api/core')).invoke;
  return _invoke(cmd, args);
}
const call = (cmd, args = {}) => (isTauri ? invoke(cmd, args) : demo.call(cmd, args));

export const api = {
  info: () => call('app_info'),
  live: () => call('snapshot'),
  snapshot: () => call('snapshot'),
  registryRead: (path) => call('registry_read', { path }),
  registryWrite: (path, name, kind, data, elevated) => call('registry_write', { path, name, kind, data, elevated }),
  registryDelete: (path, name) => call('registry_delete', { path, name }),
  registryBackups: () => call('registry_backups'),
  registryRestore: (file) => call('registry_restore', { file }),
  auditLog: () => call('audit_log'),
  regImport: (text) => call('reg_import', { text }),
  saveReport: (name, content) => call('save_report', { name, content }),
  launch: (tool) => call('launch', { tool }),
  relaunchElevated: () => call('relaunch_elevated'),
};

export async function askElevation() {
  const ok = await dialog({
    title: 'Administrator rights required',
    body: '<p>This operation writes outside HKEY_CURRENT_USER and needs administrator rights. Logbook runs elevated via UAC when permitted.</p><p>Restart the app as administrator? Windows will show a UAC consent prompt — nothing is elevated silently.</p>',
    confirm: 'Restart as administrator',
  });
  if (!ok) return;
  try { await api.relaunchElevated(); } catch (e) { toast(String(e), 'warn'); }
}

export async function exportFile(name, content) {
  if (isTauri) {
    const p = await api.saveReport(name, content);
    toast(`Saved to ${p}`, 'good', 6000);
  } else {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([content], { type: 'text/plain' }));
    a.download = name; a.click(); URL.revokeObjectURL(a.href);
  }
}
window.addEventListener('pb:export', (e) => exportFile(e.detail.name, e.detail.content));
