import { useMemo, useState } from 'react';
import {
  Calendar,
  Check,
  Clipboard,
  Code2,
  Copy,
  FileCode,
  FolderGit2,
  Laptop,
  Layers,
  Music,
  Search,
  SlidersHorizontal,
  StickyNote,
} from 'lucide-react';
import { EXPORT_FILES, REPO_AUDIT, type RepoFileSpec } from './data/portData';

type NavSection = 'preview' | 'audit' | 'files';
type TargetOs = 'win10' | 'win11';
type IslandState = 'slim' | 'collapsed' | 'expanded';
type IslandTab = 'Music' | 'Calendar' | 'Notes' | 'Clipboard' | 'Controls';
type AuditFilter = 'all' | 'ported' | 'missing';

const ISLAND_TABS: { id: IslandTab; label: string; icon: typeof Music }[] = [
  { id: 'Music', label: 'Music', icon: Music },
  { id: 'Calendar', label: 'Calendar', icon: Calendar },
  { id: 'Notes', label: 'Notes', icon: StickyNote },
  { id: 'Clipboard', label: 'Clipboard', icon: Clipboard },
  { id: 'Controls', label: 'Controls', icon: SlidersHorizontal },
];

export default function App() {
  const [section, setSection] = useState<NavSection>('preview');
  const [targetOs, setTargetOs] = useState<TargetOs>('win10');
  const [islandState, setIslandState] = useState<IslandState>('expanded');
  const [activeTab, setActiveTab] = useState<IslandTab>('Music');
  const [dockEnabled, setDockEnabled] = useState(true);
  const [dpiScale, setDpiScale] = useState<1 | 1.25 | 1.5>(1.25);

  const [auditQuery, setAuditQuery] = useState('');
  const [auditFilter, setAuditFilter] = useState<AuditFilter>('all');

  const [selectedFileId, setSelectedFileId] = useState<string>(EXPORT_FILES[0].id);
  const [copiedId, setCopiedId] = useState<string | null>(null);

  const osSpecs = useMemo(() => {
    if (targetOs === 'win10') {
      return {
        label: 'Windows 10 (Build 19045)',
        backdrop: 'SetWindowCompositionAttribute (Acrylic)',
        corners: 'CreateRoundRectRgn + SetWindowRgn',
        icons: 'Segoe MDL2 Assets (remapped)',
        taskbar: 'Shell_TrayWnd · MSTaskSwWClass',
        sparsePkg: 'Build 19041+ (graceful skip on 1809/1903)',
      };
    }
    return {
      label: 'Windows 11 (Build 22631)',
      backdrop: 'DWMWA_SYSTEMBACKDROP_TYPE (Transient)',
      corners: 'DWMWA_WINDOW_CORNER_PREFERENCE',
      icons: 'Segoe Fluent Icons (native)',
      taskbar: 'Shell_TrayWnd · DesktopWindowContentBridge',
      sparsePkg: 'Full MSIX sparse identity support',
    };
  }, [targetOs]);

  const geometry = useMemo(() => {
    const dip =
      islandState === 'slim'
        ? { w: 124, h: 6, r: 3 }
        : islandState === 'collapsed'
          ? { w: 176, h: 32, r: 16 }
          : { w: 540, h: 224, r: 24 };
    return {
      dip,
      px: {
        w: Math.round(dip.w * dpiScale),
        h: Math.round(dip.h * dpiScale),
        r: Math.round(dip.r * dpiScale),
      },
    };
  }, [islandState, dpiScale]);

  const filteredAudit = useMemo(() => {
    const q = auditQuery.trim().toLowerCase();
    return REPO_AUDIT.filter((row) => {
      if (auditFilter === 'ported' && row.status === 'missing_from_ingest') return false;
      if (auditFilter === 'missing' && row.status !== 'missing_from_ingest') return false;
      if (!q) return true;
      return (
        row.path.toLowerCase().includes(q) ||
        row.role.toLowerCase().includes(q) ||
        row.win10Note.toLowerCase().includes(q)
      );
    });
  }, [auditQuery, auditFilter]);

  const activeFile = useMemo(
    () => EXPORT_FILES.find((f) => f.id === selectedFileId) ?? EXPORT_FILES[0],
    [selectedFileId]
  );

  const handleCopy = async (id: string, text: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setCopiedId(id);
      setTimeout(() => setCopiedId((prev) => (prev === id ? null : prev)), 1600);
    } catch {
      // Ignore clipboard permission errors in restricted iframes.
    }
  };

  const sectionTitle =
    section === 'preview'
      ? 'Desktop Target Simulator'
      : section === 'audit'
        ? 'Compatibility & Ingest Audit'
        : 'Rust & GitHub Actions Sources';

  return (
    <div className="min-h-screen bg-[#0B0E14] text-slate-100 flex flex-col lg:flex-row">
      {/* Sidebar */}
      <aside className="w-full lg:w-64 shrink-0 border-b lg:border-b-0 lg:border-r border-slate-800/90 bg-[#0E1219] flex flex-col">
        <div className="px-5 py-4 border-b border-slate-800/90">
          <div className="text-base font-semibold tracking-tight text-white">PixelPerch</div>
          <div className="mt-1 text-xs text-slate-400">Win10 + Win11 Port · MSVC x64</div>
        </div>

        <nav className="p-3 flex lg:flex-col gap-1 overflow-x-auto" aria-label="Workspace sections">
          <button
            type="button"
            onClick={() => setSection('preview')}
            className={`flex items-center gap-2.5 px-3 py-2.5 rounded-lg text-sm font-medium whitespace-nowrap shrink-0 transition-colors cursor-pointer ${
              section === 'preview'
                ? 'bg-slate-800/90 text-white'
                : 'text-slate-400 hover:text-slate-200 hover:bg-slate-800/40'
            }`}
          >
            <Laptop className="w-4 h-4 shrink-0" />
            <span>Target Simulator</span>
          </button>

          <button
            type="button"
            onClick={() => setSection('audit')}
            className={`flex items-center gap-2.5 px-3 py-2.5 rounded-lg text-sm font-medium whitespace-nowrap shrink-0 transition-colors cursor-pointer ${
              section === 'audit'
                ? 'bg-slate-800/90 text-white'
                : 'text-slate-400 hover:text-slate-200 hover:bg-slate-800/40'
            }`}
          >
            <Layers className="w-4 h-4 shrink-0" />
            <span>Win10 Audit</span>
          </button>

          <button
            type="button"
            onClick={() => setSection('files')}
            className={`flex items-center gap-2.5 px-3 py-2.5 rounded-lg text-sm font-medium whitespace-nowrap shrink-0 transition-colors cursor-pointer ${
              section === 'files'
                ? 'bg-slate-800/90 text-white'
                : 'text-slate-400 hover:text-slate-200 hover:bg-slate-800/40'
            }`}
          >
            <Code2 className="w-4 h-4 shrink-0" />
            <span>Source & CI</span>
          </button>
        </nav>

        <div className="hidden lg:block mt-auto p-5 border-t border-slate-800/90 space-y-3 text-xs text-slate-400">
          <div className="flex items-center justify-between">
            <span>Target CRT</span>
            <span className="font-mono text-slate-200">+crt-static</span>
          </div>
          <div className="flex items-center justify-between">
            <span>Release Profile</span>
            <span className="font-mono text-slate-200">opt-level="s" · LTO</span>
          </div>
          <div className="flex items-center justify-between">
            <span>Standalone Binary</span>
            <span className="font-mono text-slate-200">~240 KB .exe</span>
          </div>
        </div>
      </aside>

      {/* Main Content */}
      <div className="flex-1 min-w-0 flex flex-col">
        {/* Top Bar Contract: Breadcrumb on left, 1 primary action on right */}
        <header className="h-14 px-6 border-b border-slate-800/90 flex items-center justify-between gap-8 bg-[#0B0E14]">
          <div className="text-sm text-slate-400 truncate">
            <span>PixelPerch</span>
            <span className="mx-2 text-slate-600">/</span>
            <span className="text-slate-100 font-medium">{sectionTitle}</span>
          </div>

          <button
            type="button"
            onClick={() => {
              const wf = EXPORT_FILES[0];
              void handleCopy(wf.id, wf.content);
            }}
            className="inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold rounded-lg bg-sky-500 hover:bg-sky-400 text-slate-950 transition-colors whitespace-nowrap shrink-0 cursor-pointer"
          >
            {copiedId === 'workflow' ? (
              <>
                <Check className="w-3.5 h-3.5" />
                <span>Copied build.yml</span>
              </>
            ) : (
              <>
                <Copy className="w-3.5 h-3.5" />
                <span>Copy CI Workflow</span>
              </>
            )}
          </button>
        </header>

        <main className="flex-1 p-6 max-w-6xl w-full mx-auto space-y-6">
          {/* Ingest Notice Banner — clean hairline border, zero left-border accent cliché */}
          <section className="rounded-xl border border-amber-500/30 bg-amber-500/5 px-5 py-4 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
            <div className="space-y-1">
              <div className="text-sm font-semibold text-amber-200">
                Ingest Truncation Notice & Ready-to-Build Windows 10 Output
              </div>
              <p className="text-xs leading-relaxed text-slate-300 max-w-3xl">
                The attached document was cropped at 300k characters inside <span className="font-mono text-slate-100">src/clipboard/store.rs</span>, omitting ~125 original Rust files. This workspace provides a complete, zero-bloat compiling Win10+11 crate in <span className="font-mono text-slate-100">pixelperch-win10/</span> plus <span className="font-mono text-slate-100">.github/workflows/build.yml</span> for automatic <span className="font-mono text-slate-100">.exe</span> builds.
              </p>
            </div>
            <button
              type="button"
              onClick={() => setSection('audit')}
              className="px-3.5 py-2 text-xs font-medium rounded-lg border border-slate-700 hover:border-slate-500 text-slate-200 whitespace-nowrap shrink-0 cursor-pointer"
            >
              Inspect Missing Files
            </button>
          </section>

          {section === 'preview' && (
            <div className="space-y-6">
              {/* Toolbar */}
              <div className="flex flex-wrap items-center justify-between gap-4 border-b border-slate-800/80 pb-4">
                <div className="flex items-center gap-1 p-1 bg-slate-900 border border-slate-800 rounded-lg">
                  <button
                    type="button"
                    onClick={() => setTargetOs('win10')}
                    className={`px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors cursor-pointer ${
                      targetOs === 'win10'
                        ? 'bg-slate-800 text-white'
                        : 'text-slate-400 hover:text-slate-200'
                    }`}
                  >
                    Windows 10 (19045)
                  </button>
                  <button
                    type="button"
                    onClick={() => setTargetOs('win11')}
                    className={`px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors cursor-pointer ${
                      targetOs === 'win11'
                        ? 'bg-slate-800 text-white'
                        : 'text-slate-400 hover:text-slate-200'
                    }`}
                  >
                    Windows 11 (22631)
                  </button>
                </div>

                <div className="flex flex-wrap items-center gap-3">
                  <div className="flex items-center gap-1 p-1 bg-slate-900 border border-slate-800 rounded-lg">
                    {(['slim', 'collapsed', 'expanded'] as const).map((st) => (
                      <button
                        key={st}
                        type="button"
                        onClick={() => setIslandState(st)}
                        className={`px-2.5 py-1.5 text-xs font-medium rounded-md capitalize whitespace-nowrap shrink-0 transition-colors cursor-pointer ${
                          islandState === st
                            ? 'bg-slate-800 text-white'
                            : 'text-slate-400 hover:text-slate-200'
                        }`}
                      >
                        {st}
                      </button>
                    ))}
                  </div>

                  <div className="flex items-center gap-1 p-1 bg-slate-900 border border-slate-800 rounded-lg">
                    {([1, 1.25, 1.5] as const).map((s) => (
                      <button
                        key={s}
                        type="button"
                        onClick={() => setDpiScale(s)}
                        className={`px-2.5 py-1.5 text-xs font-mono rounded-md whitespace-nowrap shrink-0 transition-colors cursor-pointer ${
                          dpiScale === s
                            ? 'bg-slate-800 text-white'
                            : 'text-slate-400 hover:text-slate-200'
                        }`}
                      >
                        {Math.round(s * 100)}%
                      </button>
                    ))}
                  </div>

                  <button
                    type="button"
                    onClick={() => setDockEnabled((v) => !v)}
                    className={`px-3 py-1.5 text-xs font-medium rounded-lg border whitespace-nowrap shrink-0 transition-colors cursor-pointer ${
                      dockEnabled
                        ? 'border-sky-500/50 bg-sky-500/10 text-sky-300'
                        : 'border-slate-800 bg-slate-900 text-slate-400'
                    }`}
                  >
                    {dockEnabled ? 'Glass Dock: On' : 'Glass Dock: Off'}
                  </button>
                </div>
              </div>

              {/* Simulated Desktop Viewport */}
              <div className="relative h-[380px] rounded-xl border border-slate-800 overflow-hidden bg-gradient-to-br from-[#161b2e] via-[#1b2238] to-[#0f1320] flex flex-col justify-between p-4 select-none">
                {/* Top Dynamic Island */}
                <div className="flex justify-center pt-1">
                  {islandState === 'slim' && (
                    <button
                      type="button"
                      onClick={() => setIslandState('expanded')}
                      aria-label="Expand PixelPerch slim line"
                      className="w-32 h-1.5 rounded-full bg-zinc-950/95 border border-white/15 hover:bg-zinc-900 transition-transform cursor-pointer"
                    />
                  )}

                  {islandState === 'collapsed' && (
                    <button
                      type="button"
                      onClick={() => setIslandState('expanded')}
                      className="w-44 h-8 px-3.5 rounded-full bg-zinc-950/90 backdrop-blur-md border border-white/12 flex items-center justify-between text-xs text-slate-100 shadow-lg hover:border-white/25 transition-colors cursor-pointer"
                    >
                      <Music className="w-3.5 h-3.5 text-sky-400" />
                      <span className="font-mono font-medium">09:42</span>
                    </button>
                  )}

                  {islandState === 'expanded' && (
                    <div className="w-full max-w-[540px] rounded-3xl bg-zinc-950/92 backdrop-blur-xl border border-white/12 p-4 shadow-2xl">
                      <div className="flex items-center justify-between gap-2 pb-3 border-b border-white/8 overflow-x-auto">
                        {ISLAND_TABS.map((t) => {
                          const Icon = t.icon;
                          const isActive = activeTab === t.id;
                          return (
                            <button
                              key={t.id}
                              type="button"
                              onClick={() => setActiveTab(t.id)}
                              className={`inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg text-xs font-medium whitespace-nowrap shrink-0 transition-colors cursor-pointer ${
                                isActive
                                  ? 'bg-white/12 text-white'
                                  : 'text-slate-400 hover:text-slate-200'
                              }`}
                            >
                              <Icon className="w-3.5 h-3.5" />
                              <span>{t.label}</span>
                            </button>
                          );
                        })}
                      </div>

                      <div className="pt-4 pb-2 flex items-start justify-between gap-4">
                        <div className="space-y-1.5">
                          <div className="text-base font-semibold text-white">
                            {activeTab} · 09:42
                          </div>
                          <div className="text-xs text-slate-300">
                            {targetOs === 'win10'
                              ? 'Running Win10 Acrylic WCA + CreateRoundRectRgn + Segoe MDL2 Assets'
                              : 'Running Win11 DWM Transient Backdrop + Native DWM Round Corners'}
                          </div>
                        </div>
                        <button
                          type="button"
                          onClick={() => setIslandState('collapsed')}
                          className="px-2.5 py-1 text-xs rounded-md bg-white/8 hover:bg-white/14 text-slate-300 whitespace-nowrap shrink-0 cursor-pointer"
                        >
                          Collapse
                        </button>
                      </div>
                    </div>
                  )}
                </div>

                {/* Bottom Glass Dock or Standard Windows Taskbar */}
                <div className="flex justify-center pb-1">
                  {dockEnabled ? (
                    <div className="px-4 h-12 rounded-2xl bg-zinc-950/85 backdrop-blur-xl border border-white/12 flex items-center gap-5 shadow-xl">
                      <FolderGit2 className="w-5 h-5 text-sky-400" />
                      <Search className="w-5 h-5 text-slate-200" />
                      <Clipboard className="w-5 h-5 text-slate-200" />
                      <Calendar className="w-5 h-5 text-slate-200" />
                      <Music className="w-5 h-5 text-slate-200" />
                      <SlidersHorizontal className="w-5 h-5 text-slate-400" />
                    </div>
                  ) : (
                    <div className="w-full h-10 rounded-lg bg-slate-950/90 border border-slate-800 px-4 flex items-center justify-between text-xs text-slate-400">
                      <span>Windows Explorer Taskbar Visible ({osSpecs.taskbar})</span>
                      <span className="font-mono">09:42</span>
                    </div>
                  )}
                </div>
              </div>

              {/* Runtime Dispatch Matrix */}
              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                <div className="rounded-xl border border-slate-800 bg-slate-900/50 p-5 space-y-3">
                  <h2 className="text-sm font-semibold text-white">Active OS Dispatch Profile</h2>
                  <dl className="space-y-2.5 text-xs">
                    <div className="flex justify-between gap-4 border-b border-slate-800/70 pb-2">
                      <dt className="text-slate-400">OS Target</dt>
                      <dd className="font-mono text-slate-100 text-right">{osSpecs.label}</dd>
                    </div>
                    <div className="flex justify-between gap-4 border-b border-slate-800/70 pb-2">
                      <dt className="text-slate-400">Glass Surface</dt>
                      <dd className="font-mono text-slate-100 text-right">{osSpecs.backdrop}</dd>
                    </div>
                    <div className="flex justify-between gap-4 border-b border-slate-800/70 pb-2">
                      <dt className="text-slate-400">Corner Masking</dt>
                      <dd className="font-mono text-slate-100 text-right">{osSpecs.corners}</dd>
                    </div>
                    <div className="flex justify-between gap-4">
                      <dt className="text-slate-400">Icon Font</dt>
                      <dd className="font-mono text-slate-100 text-right">{osSpecs.icons}</dd>
                    </div>
                  </dl>
                </div>

                <div className="rounded-xl border border-slate-800 bg-slate-900/50 p-5 space-y-3">
                  <h2 className="text-sm font-semibold text-white">DPI & Binary Budget</h2>
                  <dl className="space-y-2.5 text-xs">
                    <div className="flex justify-between gap-4 border-b border-slate-800/70 pb-2">
                      <dt className="text-slate-400">Logical Size (DIP)</dt>
                      <dd className="font-mono text-slate-100">
                        {geometry.dip.w} × {geometry.dip.h} · r={geometry.dip.r}
                      </dd>
                    </div>
                    <div className="flex justify-between gap-4 border-b border-slate-800/70 pb-2">
                      <dt className="text-slate-400">Physical Pixels ({Math.round(dpiScale * 100)}%)</dt>
                      <dd className="font-mono text-slate-100">
                        {geometry.px.w} × {geometry.px.h} · r={geometry.px.r}
                      </dd>
                    </div>
                    <div className="flex justify-between gap-4 border-b border-slate-800/70 pb-2">
                      <dt className="text-slate-400">Sparse Package Identity</dt>
                      <dd className="font-mono text-slate-100 text-right">{osSpecs.sparsePkg}</dd>
                    </div>
                    <div className="flex justify-between gap-4">
                      <dt className="text-slate-400">Binary Footprint Config</dt>
                      <dd className="font-mono text-slate-100">opt-level="s" · fat LTO · stripped</dd>
                    </div>
                  </dl>
                </div>
              </div>
            </div>
          )}

          {section === 'audit' && (
            <div className="space-y-4">
              <div className="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                <div className="relative flex-1 max-w-sm">
                  <Search className="w-4 h-4 text-slate-500 absolute left-3 top-1/2 -translate-y-1/2" />
                  <input
                    type="text"
                    value={auditQuery}
                    onChange={(e) => setAuditQuery(e.target.value)}
                    placeholder="Filter files or Windows APIs..."
                    className="w-full pl-9 pr-3 py-2 text-sm bg-slate-900 border border-slate-800 rounded-lg text-slate-100 placeholder:text-slate-500 focus:outline-none focus:border-sky-500"
                  />
                </div>

                <div className="flex items-center gap-1 p-1 bg-slate-900 border border-slate-800 rounded-lg">
                  {(
                    [
                      { id: 'all', label: 'All Entries' },
                      { id: 'ported', label: 'Built / Ported' },
                      { id: 'missing', label: 'Cropped in Ingest' },
                    ] as const
                  ).map((f) => (
                    <button
                      key={f.id}
                      type="button"
                      onClick={() => setAuditFilter(f.id)}
                      className={`px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap shrink-0 transition-colors cursor-pointer ${
                        auditFilter === f.id
                          ? 'bg-slate-800 text-white'
                          : 'text-slate-400 hover:text-slate-200'
                      }`}
                    >
                      {f.label}
                    </button>
                  ))}
                </div>
              </div>

              <div className="rounded-xl border border-slate-800 overflow-hidden bg-slate-900/40">
                <div className="overflow-x-auto">
                  <table className="w-full text-left border-collapse text-xs">
                    <thead>
                      <tr className="border-b border-slate-800 text-slate-400 bg-slate-900/80">
                        <th className="py-3 px-4 font-medium">File / Module</th>
                        <th className="py-3 px-4 font-medium">Role</th>
                        <th className="py-3 px-4 font-medium">Status</th>
                        <th className="py-3 px-4 font-medium">Windows 10 & Size Strategy</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-slate-800/70">
                      {filteredAudit.length === 0 ? (
                        <tr>
                          <td colSpan={4} className="py-8 px-4 text-center text-slate-400">
                            No modules match your search filter.
                          </td>
                        </tr>
                      ) : (
                        filteredAudit.map((item: RepoFileSpec) => (
                          <tr key={item.path} className="hover:bg-slate-800/30 transition-colors">
                            <td className="py-3 px-4 font-mono text-slate-100 whitespace-nowrap">
                              {item.path}
                            </td>
                            <td className="py-3 px-4 text-slate-300 whitespace-nowrap">
                              {item.role}
                            </td>
                            <td className="py-3 px-4 whitespace-nowrap">
                              {item.status === 'new' && (
                                <span className="text-emerald-400 font-medium">Created</span>
                              )}
                              {item.status === 'updated' && (
                                <span className="text-sky-400 font-medium">Updated</span>
                              )}
                              {item.status === 'missing_from_ingest' && (
                                <span className="text-amber-400 font-medium">Ingest Cropped</span>
                              )}
                            </td>
                            <td className="py-3 px-4 text-slate-300 leading-relaxed">
                              {item.win10Note}
                            </td>
                          </tr>
                        ))
                      )}
                    </tbody>
                  </table>
                </div>
              </div>
            </div>
          )}

          {section === 'files' && (
            <div className="grid grid-cols-1 lg:grid-cols-12 gap-5">
              <div className="lg:col-span-4 space-y-1.5">
                {EXPORT_FILES.map((file) => {
                  const active = file.id === activeFile.id;
                  return (
                    <button
                      key={file.id}
                      type="button"
                      onClick={() => setSelectedFileId(file.id)}
                      className={`w-full text-left px-3.5 py-3 rounded-lg border transition-colors cursor-pointer ${
                        active
                          ? 'border-slate-700 bg-slate-800/80 text-white'
                          : 'border-transparent hover:bg-slate-900 text-slate-400 hover:text-slate-200'
                      }`}
                    >
                      <div className="flex items-center gap-2 text-sm font-medium">
                        <FileCode className="w-4 h-4 shrink-0 text-sky-400" />
                        <span className="font-mono truncate">{file.filename}</span>
                      </div>
                      <div className="mt-1 text-xs text-slate-400 truncate">{file.path}</div>
                    </button>
                  );
                })}
              </div>

              <div className="lg:col-span-8 rounded-xl border border-slate-800 bg-[#0d1117] flex flex-col overflow-hidden">
                <div className="px-4 py-3 border-b border-slate-800 flex items-center justify-between gap-4 bg-slate-900/60">
                  <div className="min-w-0">
                    <div className="font-mono text-xs text-slate-100 truncate">{activeFile.path}</div>
                    <div className="text-xs text-slate-400 truncate">{activeFile.summary}</div>
                  </div>
                  <button
                    type="button"
                    onClick={() => void handleCopy(activeFile.id, activeFile.content)}
                    className="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-medium rounded-md border border-slate-700 hover:border-slate-500 text-slate-200 whitespace-nowrap shrink-0 cursor-pointer"
                  >
                    {copiedId === activeFile.id ? (
                      <>
                        <Check className="w-3.5 h-3.5 text-emerald-400" />
                        <span>Copied</span>
                      </>
                    ) : (
                      <>
                        <Copy className="w-3.5 h-3.5" />
                        <span>Copy</span>
                      </>
                    )}
                  </button>
                </div>
                <pre className="p-4 text-xs leading-relaxed text-slate-200 overflow-x-auto max-h-[460px]">
                  <code>{activeFile.content}</code>
                </pre>
              </div>
            </div>
          )}
        </main>
      </div>
    </div>
  );
}
