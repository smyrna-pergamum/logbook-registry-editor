// Demo dataset for browser preview ONLY (the desktop build never uses it).

let seed = 11;
const rnd = () => Math.random();
const pick = (a) => a[Math.floor(Math.random() * a.length)];
const iso = (hoursAgo) => new Date(Date.now() - hoursAgo * 3600e3).toISOString();

const hives = ['HKEY_CLASSES_ROOT', 'HKEY_CURRENT_USER', 'HKEY_LOCAL_MACHINE', 'HKEY_USERS', 'HKEY_CURRENT_CONFIG'];
const keys = [
  'HKEY_CURRENT_USER\\Software\\Logbook', 'HKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Run',
  'HKEY_LOCAL_MACHINE\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Run', 'HKEY_LOCAL_MACHINE\\SOFTWARE\\Wow6432Node\\SomeVendor',
  'HKEY_CURRENT_USER\\Environment', 'HKEY_LOCAL_MACHINE\\SYSTEM\\CurrentControlSet\\Control\\Session Manager',
];
const valuesFor = (k) => k.includes('Run') ? [
  { name: '(Default)', kind: 'REG_SZ', data: '', display: '(default value)' },
  { name: 'EnableLUA', kind: 'REG_DWORD', data: '0x1', display: '0x00000001 (1)' },
  { name: 'InstallDate', kind: 'REG_DWORD', data: '0x6735A1C0', display: '0x6735A1C0 (1731568064)' },
  { name: 'PathExt', kind: 'REG_MULTI_SZ', data: '.COM\n.EXE\n.BAT\n.CMD', display: '.COM .EXE .BAT .CMD' },
] : [
  { name: '(Default)', kind: 'REG_SZ', data: 'default', display: 'default' },
  { name: 'EnableLUA', kind: 'REG_DWORD', data: '0x1', display: '0x00000001 (1)' },
  { name: 'Timeout', kind: 'REG_QWORD', data: '900', display: '0x0000000000000384 (900)' },
];

export const demo = {
  async call(cmd, args = {}) {
    await new Promise((r) => setTimeout(r, cmd === 'registry_read' ? 220 : 260 + Math.random() * 300));
    switch (cmd) {
      case 'snapshot': {
        const cpu = 12 + Math.random() * 10;
        const GB = 1024 ** 3;
        return {
          seq: 1, ts: Date.now() / 1000, uptime: 3600 * 5,
          cpu: { total: cpu, perCore: [cpu, cpu, cpu, cpu], brand: 'Demo Processor', frequency: 2400, logical: 4, physical: 2 },
          mem: { total: 16 * GB, used: 8 * GB, available: 8 * GB, swapTotal: 4 * GB, swapUsed: 0.2 * GB },
          nets: [{ name: 'Wi-Fi', rxBps: 1e6, txBps: 2e5, rxTotal: 1e10, txTotal: 2e9 }],
          netRx: 1e6, netTx: 2e5,
          procs: [], threadTotal: 40,
        };
      }
      case 'app_info':
        return { name: 'Logbook Registry Editor', version: '0.1.0', platform: 'windows', elevated: false, hostname: 'DESKTOP-2Q9J1H', os: 'Microsoft Windows 11 Pro', user: 'DESKTOP-2Q9J1H\\Admin' };
      case 'registry_read': {
        const k = args.path || keys[0];
        const values = valuesFor(k);
        const subs = k.includes('Software') ? ['Classes', 'Clients', 'Microsoft', 'Policies', 'WOW6432Node'] : [];
        return { path: k, values, subkeys: subs, count: values.length, blocked: k.toUpperCase().includes('SAM') || k.toUpperCase().includes('SECURITY') || k.toUpperCase().includes('BCD') };
      }
      case 'registry_write':
        return { ok: true, message: `[demo] Would write ${args.kind} ${args.name} = ${args.data} under ${args.path} with backup`, backup: `backup-${Date.now()}.reg` };
      case 'registry_delete':
        return { ok: true, message: `[demo] Would delete value ${args.name} under ${args.path}`, backup: `backup-${Date.now()}.reg` };
      case 'registry_backups':
        return [{ file: '20261201-093000-HKCU_Software_Logbook.reg', size: 2048, ts: Date.now() / 1000 }];
      case 'registry_restore':
        return { ok: true, message: `[demo] Would restore backup ${args.file}` };
      case 'audit_log':
        return [
          { ts: Date.now() / 1000 - 3600, action: 'registry.write', args: { path: 'HKCU\\Software\\Logbook', name: 'EnableLUA', kind: 'REG_DWORD', data: '0x1' }, ok: true, message: 'Value saved', elevated: false, user: 'DESKTOP-2Q9J1H\\Admin' },
        ];
      case 'reg_import': {
        const bad = args.text.split('\n').length > 50;
        return { ok: true, ops: 3, errors: bad ? [{ line: 7, message: 'Bad value line' }] : [], legacy: false };
      }
      case 'save_report': return `Documents\\Logbook Registry Editor\\Reports\\${args.name}`;
      case 'launch': case 'relaunch_elevated': return null;
      default: throw new Error(`Unknown command ${cmd}`);
    }
  },
};
