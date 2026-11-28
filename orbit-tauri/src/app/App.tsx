import { IconBrandGithub } from "@tabler/icons-react";
import { ArrowUpRight, Code2, FolderGit2, FolderOpen, Layers3, Plus, Search, Settings2, Sparkles } from "lucide-react";

export default function App() {
    return (
        <div className="flex h-screen w-full overflow-hidden bg-[#090b10] text-slate-200 antialiased selection:bg-indigo-500/30 selection:text-indigo-200">
            {/* Sidebar */}
            <aside className="flex h-full w-64 shrink-0 flex-col border-r border-white/6 bg-[#0c0f16]">
                {/* Brand */}
                <div className="flex h-15 shrink-0 items-center gap-3 border-b border-white/6 px-5">
                    <div className="flex size-8 items-center justify-center rounded-lg border border-indigo-400/20 bg-indigo-500/15 text-indigo-400 shadow-[inset_0_1px_0_0_rgba(255,255,255,0.08)]">
                        <Layers3 size={18} />
                    </div>
                    <span className="text-base font-semibold tracking-tight text-white">orbit</span>
                    <span className="ml-auto rounded-md border border-white/8 bg-white/3 px-2 py-0.5 text-[10px] font-medium tracking-wider text-slate-400">DEV</span>
                </div>

                {/* Navigation */}
                <nav className="flex-1 overflow-y-auto px-3.5 pt-6">
                    <p className="mb-2.5 px-2.5 text-[10px] font-semibold tracking-[0.16em] text-slate-500 uppercase">Workspace</p>

                    <button
                        type="button"
                        className="flex w-full items-center gap-3 rounded-lg border border-indigo-400/15 bg-indigo-500/12 px-3 py-2.5 text-sm font-medium text-indigo-300 shadow-[inset_0_1px_0_0_rgba(255,255,255,0.06)] transition"
                    >
                        <FolderGit2 size={17} className="text-indigo-400" />
                        <span>All projects</span>
                        <span className="ml-auto rounded-md bg-indigo-500/20 px-1.5 py-0.5 text-[11px] font-medium text-indigo-300">0</span>
                    </button>

                    <button type="button" className="mt-1 flex w-full items-center gap-3 rounded-lg px-3 py-2.5 text-sm text-slate-400 transition hover:bg-white/4 hover:text-slate-200">
                        <Layers3 size={17} className="text-slate-500" />
                        <span>Workspaces</span>
                    </button>
                </nav>

                {/* Sidebar Footer */}
                <div className="shrink-0 border-t border-white/6 p-3.5">
                    <button type="button" className="flex w-full items-center gap-3 rounded-lg px-3 py-2 text-sm text-slate-400 transition hover:bg-white/4 hover:text-slate-200">
                        <Settings2 size={16} className="text-slate-500" />
                        <span>Settings</span>
                    </button>

                    <div className="mt-3 flex items-center gap-2.5 rounded-lg border border-white/5 bg-white/2 px-3 py-2 text-xs text-slate-400">
                        <span className="relative flex size-2">
                            <span className="absolute inline-flex h-full w-full animate-ping rounded-full bg-emerald-400 opacity-50" />
                            <span className="relative inline-flex size-2 rounded-full bg-emerald-500" />
                        </span>
                        <span>Orbit is ready</span>
                    </div>
                </div>
            </aside>

            {/* Main Scrollable Area */}
            <main className="relative flex min-w-0 flex-1 flex-col overflow-x-hidden overflow-y-auto">
                {/* Ambient Top Glow */}
                <div className="pointer-events-none absolute -top-56 left-1/2 h-105 w-170 -translate-x-1/2 rounded-full bg-indigo-600/8 blur-[120px]" />

                {/* Sticky Header */}
                <header className="sticky top-0 z-20 flex h-15 shrink-0 items-center justify-between border-b border-white/6 bg-[#090b10]/80 px-8 backdrop-blur-md">
                    <div className="flex items-center gap-2 text-sm text-slate-500">
                        <FolderOpen size={15} className="text-slate-400" />
                        <span>/</span>
                        <span className="font-medium text-slate-200">All projects</span>
                    </div>

                    <div className="flex items-center gap-3">
                        <button
                            type="button"
                            className="flex items-center gap-2.5 rounded-lg border border-white/8 bg-white/3 px-3 py-1.5 text-xs text-slate-400 transition hover:border-white/[0.14] hover:bg-white/5 hover:text-slate-300"
                        >
                            <Search size={13} className="text-slate-500" />
                            <span>Search projects...</span>
                            <kbd className="ml-6 rounded border border-white/10 bg-white/4 px-1.5 py-0.5 font-mono text-[10px] text-slate-400">⌘ K</kbd>
                        </button>

                        <div className="flex size-8 items-center justify-center rounded-full border border-white/10 bg-linear-to-b from-white/8 to-white/2 text-xs font-semibold text-slate-300">A</div>
                    </div>
                </header>

                {/* Page Container */}
                <div className="relative mx-auto flex w-full max-w-5xl flex-1 flex-col px-8 py-9">
                    {/* Hero Row */}
                    <div className="flex flex-wrap items-end justify-between gap-4">
                        <div>
                            <p className="mb-1.5 text-[11px] font-semibold tracking-[0.16em] text-indigo-400 uppercase">Your development space</p>
                            <h1 className="text-3xl font-semibold tracking-tight text-white">Projects</h1>
                            <p className="mt-1.5 text-sm text-slate-400">Your local projects, gathered in one place.</p>
                        </div>

                        <button
                            type="button"
                            className="flex items-center gap-2 rounded-lg bg-indigo-500 px-4 py-2.5 text-sm font-medium text-white shadow-[0_1px_2px_rgba(0,0,0,0.4),inset_0_1px_0_0_rgba(255,255,255,0.2)] transition hover:bg-indigo-400 active:translate-y-px"
                        >
                            <Plus size={16} />
                            <span>Add project</span>
                        </button>
                    </div>

                    {/* Stats Row */}
                    <div className="mt-8 grid grid-cols-1 gap-4 sm:grid-cols-3">
                        {[
                            { label: "Total projects", value: "0", hint: "Standalone repos", icon: Code2 },
                            { label: "Workspaces", value: "0", hint: "Monorepo roots", icon: Layers3 },
                            { label: "Languages", value: "0", hint: "Detected stacks", icon: FolderGit2 },
                        ].map(({ label, value, hint, icon: Icon }) => (
                            <div
                                key={label}
                                className="group rounded-xl border border-white/[0.07] bg-white/2.5 p-5 shadow-[inset_0_1px_0_0_rgba(255,255,255,0.04)] transition hover:border-white/12 hover:bg-white/4"
                            >
                                <div className="flex items-center justify-between">
                                    <span className="text-xs font-medium text-slate-400">{label}</span>
                                    <div className="flex size-7 items-center justify-center rounded-md border border-white/6 bg-white/3 text-slate-500 transition group-hover:text-indigo-400">
                                        <Icon size={14} />
                                    </div>
                                </div>
                                <div className="mt-3 flex items-baseline justify-between">
                                    <p className="text-2xl font-semibold tracking-tight text-white">{value}</p>
                                    <span className="text-[11px] text-slate-500">{hint}</span>
                                </div>
                            </div>
                        ))}
                    </div>

                    {/* Empty State Card */}
                    <div className="relative mt-6 flex min-h-85 flex-1 flex-col items-center justify-center overflow-hidden rounded-2xl border border-dashed border-white/10 bg-[#0c0f16]/70 px-6 py-14 text-center">
                        {/* Subtle radial dot pattern */}
                        <div
                            className="pointer-events-none absolute inset-0 opacity-35"
                            style={{
                                backgroundImage: "radial-gradient(rgba(148, 163, 184, 0.16) 1px, transparent 1px)",
                                backgroundSize: "20px 20px",
                            }}
                        />

                        <div className="relative mb-6">
                            <div className="absolute -inset-2 rounded-2xl bg-indigo-500/20 blur-xl" />
                            <div className="relative flex size-16 items-center justify-center rounded-2xl border border-indigo-400/25 bg-indigo-500/12 text-indigo-400 shadow-[inset_0_1px_0_0_rgba(255,255,255,0.12)]">
                                <FolderGit2 size={28} strokeWidth={1.6} />
                            </div>
                            <div className="absolute -right-2 -bottom-2 flex size-7 items-center justify-center rounded-lg border border-[#0c0f16] bg-slate-800 text-indigo-300 shadow-md">
                                <Sparkles size={13} />
                            </div>
                        </div>

                        <h2 className="relative text-lg font-semibold tracking-tight text-white">Your orbit is waiting</h2>
                        <p className="relative mt-2 max-w-md text-sm leading-6 text-slate-400">
                            Your projects will appear here once you scan a directory. Let&apos;s find what you&apos;ve been building.
                        </p>

                        <button
                            type="button"
                            className="relative mt-7 flex items-center gap-2 rounded-lg border border-white/12 bg-white/5 px-4 py-2.5 text-sm font-medium text-slate-200 shadow-[inset_0_1px_0_0_rgba(255,255,255,0.06)] transition hover:border-indigo-400/40 hover:bg-indigo-500/15 hover:text-white"
                        >
                            <Search size={15} className="text-indigo-400" />
                            <span>Scan for projects</span>
                            <ArrowUpRight size={14} className="ml-0.5 text-slate-400" />
                        </button>

                        <div className="relative mt-5 flex items-center gap-2 text-[11px] text-slate-500">
                            <span className="rounded border border-white/6 bg-white/2 px-2 py-0.5">Rust</span>
                            <span className="rounded border border-white/6 bg-white/2 px-2 py-0.5">JavaScript</span>
                            <span className="rounded border border-white/6 bg-white/2 px-2 py-0.5">TypeScript</span>
                        </div>
                    </div>

                    {/* Footer */}
                    <footer className="mt-8 flex shrink-0 items-center justify-between border-t border-white/5 pt-5 text-[11px] text-slate-500">
                        <span>Orbit · Local project discovery</span>
                        <span className="flex items-center gap-1.5 text-slate-400">
                            <IconBrandGithub size={13} />
                            <span>Built for developers</span>
                        </span>
                    </footer>
                </div>
            </main>
        </div>
    );
}
