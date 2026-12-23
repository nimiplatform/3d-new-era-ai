import { useRef, useState } from 'react';
import {
  Download,
  FolderOpen,
  Play,
  RefreshCw,
  Sparkles,
  X,
} from 'lucide-react';
import {
  applyProposalToEngine,
  generateFloorPlanProposal,
  SCENE_ARCHITECT_SLOT_ID,
  type AppliedToolStep,
  type FloorPlanAiProposal,
} from '../nimi/floorplan-ai';
import type {
  NewEraAgentToolSpec,
  NewEraEngineBridge,
  NewEraProjectSummary,
} from '../wasm/newera-bridge';

export interface ArchitectHistoryEntry {
  readonly id: string;
  readonly prompt: string;
  readonly proposal: FloorPlanAiProposal;
  readonly appliedSteps?: readonly AppliedToolStep[];
}

interface NimiArchitectDrawerProps {
  readonly open: boolean;
  readonly onClose: () => void;
  readonly bridge: NewEraEngineBridge | null;
  readonly summary: NewEraProjectSummary | null;
  readonly tools: readonly NewEraAgentToolSpec[];
  readonly history: readonly ArchitectHistoryEntry[];
  readonly onHistoryChange: (
    updater: (prev: readonly ArchitectHistoryEntry[]) => readonly ArchitectHistoryEntry[],
  ) => void;
  readonly onSummaryUpdated: (next: NewEraProjectSummary) => void;
}

export function NimiArchitectDrawer({
  open,
  onClose,
  bridge,
  summary,
  tools,
  history,
  onHistoryChange,
  onSummaryUpdated,
}: NimiArchitectDrawerProps) {
  const [prompt, setPrompt] = useState('');
  const [busy, setBusy] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  if (!open) return null;

  const handleRefresh = () => {
    if (!bridge) return;
    try {
      onSummaryUpdated(bridge.getProjectSummary());
      setNotice(null);
    } catch (error) {
      setNotice(error instanceof Error ? error.message : String(error));
    }
  };

  const handleExportNewera = () => {
    if (!bridge) return;
    try {
      const bytes = bridge.exportProjectBytes();
      const copy = new Uint8Array(bytes.byteLength);
      copy.set(bytes);
      const blob = new Blob([copy], { type: 'application/octet-stream' });
      const url = URL.createObjectURL(blob);
      const safeName = (summary?.name || 'project')
        .replace(/[^a-z0-9._-]+/giu, '-')
        .replace(/^-+|-+$/gu, '') || 'project';
      const anchor = document.createElement('a');
      anchor.href = url;
      anchor.download = safeName.endsWith('.newera') ? safeName : `${safeName}.newera`;
      document.body.appendChild(anchor);
      anchor.click();
      anchor.remove();
      URL.revokeObjectURL(url);
      setNotice(`Exported ${anchor.download} (${bytes.byteLength.toLocaleString()} bytes).`);
    } catch (error) {
      setNotice(error instanceof Error ? error.message : String(error));
    }
  };

  const handleImportFile = async (event: React.ChangeEvent<HTMLInputElement>) => {
    const file = event.target.files?.[0];
    event.target.value = '';
    if (!file || !bridge) return;
    try {
      const buffer = await file.arrayBuffer();
      const next = bridge.loadProjectBytes(file.name, new Uint8Array(buffer));
      onSummaryUpdated(next);
      setNotice(`Loaded ${file.name} (${next.roomCount} rooms, ${next.wallCount} walls).`);
    } catch (error) {
      setNotice(`Could not open ${file.name}: ${error instanceof Error ? error.message : String(error)}`);
    }
  };

  const handleGenerate = async (event: React.FormEvent) => {
    event.preventDefault();
    if (!bridge || busy) return;
    const trimmed = prompt.trim();
    if (!trimmed) return;

    setBusy(true);
    setNotice(null);
    try {
      const currentSummary = bridge.getProjectSummary();
      onSummaryUpdated(currentSummary);
      const result = await generateFloorPlanProposal(trimmed, currentSummary, tools);
      if (result.status === 'ok') {
        const entry: ArchitectHistoryEntry = {
          id: `${Date.now()}-${Math.random().toString(36).slice(2, 8)}`,
          prompt: trimmed,
          proposal: result.proposal,
        };
        onHistoryChange((prev) => [entry, ...prev].slice(0, 12));
        setPrompt('');
      } else if (result.status === 'connection-required') {
        // Nimi Center opens automatically via requireNimiRuntime when prompted; keep draft intact.
        if (!result.prompted) {
          setNotice('Connect Nimi in Nimi Center to run the AI Floor-Plan Architect.');
        }
      } else if (result.status === 'error') {
        setNotice(result.message);
      }
    } finally {
      setBusy(false);
    }
  };

  const handleApplyProposal = (entryId: string) => {
    if (!bridge) return;
    const entry = history.find((item) => item.id === entryId);
    if (!entry) return;
    try {
      const { steps, summary: updated } = applyProposalToEngine(bridge, entry.proposal);
      onSummaryUpdated(updated);
      onHistoryChange((prev) =>
        prev.map((item) => (item.id === entryId ? { ...item, appliedSteps: steps } : item)),
      );
      const okCount = steps.filter((s) => s.outcome.ok).length;
      setNotice(`Applied ${okCount}/${steps.length} CAD operation(s) to ${updated.name}.`);
    } catch (error) {
      setNotice(error instanceof Error ? error.message : String(error));
    }
  };

  return (
    <aside
      aria-label="AI Floor-Plan Architect and Project Drawer"
      className="fixed top-3 right-3 bottom-16 z-30 flex w-[360px] max-w-[calc(100vw-24px)] flex-col overflow-hidden rounded-xl border border-slate-700/80 bg-slate-950/95 text-slate-100 shadow-2xl backdrop-blur"
    >
      <header className="flex items-center justify-between border-b border-slate-800 px-4 py-3">
        <div className="flex items-center gap-2">
          <Sparkles className="h-4 w-4 text-amber-400" />
          <h2 className="text-sm font-semibold tracking-tight">AI Architect &amp; .newera</h2>
        </div>
        <button
          type="button"
          onClick={onClose}
          aria-label="Close drawer"
          className="rounded-md p-1 text-slate-400 hover:bg-slate-800 hover:text-slate-100"
        >
          <X className="h-4 w-4" />
        </button>
      </header>

      <div className="flex-1 space-y-4 overflow-y-auto p-4 text-xs">
        <section className="rounded-lg border border-slate-800 bg-slate-900/70 p-3">
          <div className="mb-2 flex items-center justify-between">
            <span className="font-medium text-slate-200">
              {summary ? summary.name : 'Waiting for CAD engine…'}
            </span>
            <button
              type="button"
              onClick={handleRefresh}
              disabled={!bridge}
              aria-label="Refresh project summary"
              className="inline-flex items-center gap-1 rounded px-1.5 py-0.5 text-slate-400 hover:bg-slate-800 hover:text-slate-100 disabled:opacity-40"
            >
              <RefreshCw className="h-3 w-3" />
              Refresh
            </button>
          </div>
          {summary ? (
            <dl className="grid grid-cols-2 gap-2 text-[11px] text-slate-300">
              <div className="rounded bg-slate-950/70 px-2 py-1">
                <dt className="text-slate-500">Rooms</dt>
                <dd className="font-mono text-sm text-slate-100">{summary.roomCount}</dd>
              </div>
              <div className="rounded bg-slate-950/70 px-2 py-1">
                <dt className="text-slate-500">Walls</dt>
                <dd className="font-mono text-sm text-slate-100">{summary.wallCount}</dd>
              </div>
              <div className="rounded bg-slate-950/70 px-2 py-1">
                <dt className="text-slate-500">Furniture</dt>
                <dd className="font-mono text-sm text-slate-100">{summary.furnitureCount}</dd>
              </div>
              <div className="rounded bg-slate-950/70 px-2 py-1">
                <dt className="text-slate-500">Total Area</dt>
                <dd className="font-mono text-sm text-slate-100">{summary.totalAreaM2} m²</dd>
              </div>
            </dl>
          ) : null}

          <div className="mt-3 flex gap-2">
            <input
              ref={fileInputRef}
              type="file"
              accept=".newera,.sh3d,.json,.zip"
              onChange={handleImportFile}
              className="hidden"
            />
            <button
              type="button"
              onClick={() => fileInputRef.current?.click()}
              disabled={!bridge}
              className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-md border border-slate-700 bg-slate-800 px-2.5 py-1.5 font-medium text-slate-100 hover:bg-slate-700 disabled:opacity-40"
            >
              <FolderOpen className="h-3.5 w-3.5" />
              Open .newera / .sh3d
            </button>
            <button
              type="button"
              onClick={handleExportNewera}
              disabled={!bridge}
              className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-md border border-slate-700 bg-slate-800 px-2.5 py-1.5 font-medium text-slate-100 hover:bg-slate-700 disabled:opacity-40"
            >
              <Download className="h-3.5 w-3.5" />
              Export .newera
            </button>
          </div>
        </section>

        <section className="space-y-2 rounded-lg border border-slate-800 bg-slate-900/70 p-3">
          <div className="flex items-center justify-between gap-2">
            <span className="font-medium text-slate-200">AI Floor-Plan Architect</span>
            <nimi-model-pill slot-id={SCENE_ARCHITECT_SLOT_ID}></nimi-model-pill>
          </div>
          <p className="text-[11px] leading-relaxed text-slate-400">
            Describe walls, rooms, or furniture edits. Proposals run directly on the live Rust
            floor-plan engine via validated <code className="text-slate-300">newera-agent</code>{' '}
            CAD tools only when you click Apply.
          </p>
          <form onSubmit={handleGenerate} className="space-y-2">
            <textarea
              value={prompt}
              onChange={(event) => setPrompt(event.target.value)}
              rows={3}
              placeholder="e.g. Add a study desk and bookshelf along the north wall of the bedroom"
              className="w-full resize-none rounded-md border border-slate-700 bg-slate-950 p-2 text-xs text-slate-100 placeholder:text-slate-500 focus:border-amber-400 focus:outline-none"
            />
            <button
              type="submit"
              disabled={!bridge || busy || prompt.trim().length === 0}
              className="inline-flex w-full items-center justify-center gap-1.5 rounded-md bg-amber-500 px-3 py-1.5 font-semibold text-slate-950 hover:bg-amber-400 disabled:opacity-40"
            >
              <Sparkles className="h-3.5 w-3.5" />
              {busy ? 'Planning floor-plan edits…' : 'Propose CAD Edits'}
            </button>
          </form>
        </section>

        {notice ? (
          <div
            role="status"
            className="rounded-md border border-amber-500/40 bg-amber-950/40 px-3 py-2 text-[11px] text-amber-200"
          >
            {notice}
          </div>
        ) : null}

        {history.length > 0 ? (
          <section className="space-y-2">
            <h3 className="text-[11px] font-semibold uppercase tracking-wider text-slate-400">
              AI Proposals
            </h3>
            {history.map((entry) => (
              <div
                key={entry.id}
                className="space-y-2 rounded-lg border border-slate-800 bg-slate-900/60 p-3"
              >
                <div className="text-[11px] text-slate-400">&ldquo;{entry.prompt}&rdquo;</div>
                <p className="text-xs leading-relaxed text-slate-100">{entry.proposal.summary}</p>
                {entry.proposal.toolCalls.length > 0 ? (
                  <div className="space-y-1">
                    {entry.proposal.toolCalls.map((call, index) => (
                      <div
                        key={`${entry.id}-${index}`}
                        className="rounded bg-slate-950/80 px-2 py-1 font-mono text-[10px] text-emerald-300"
                      >
                        {call.tool}({JSON.stringify(call.args)})
                      </div>
                    ))}
                    <button
                      type="button"
                      onClick={() => handleApplyProposal(entry.id)}
                      className="mt-1 inline-flex items-center gap-1.5 rounded-md bg-emerald-600 px-2.5 py-1 text-[11px] font-medium text-white hover:bg-emerald-500"
                    >
                      <Play className="h-3 w-3" />
                      {entry.appliedSteps ? 'Re-apply CAD Operations' : 'Apply to Floor Plan'}
                    </button>
                  </div>
                ) : null}
                {entry.appliedSteps ? (
                  <div className="space-y-1 border-t border-slate-800 pt-2 text-[10px] text-slate-300">
                    {entry.appliedSteps.map((step, index) => (
                      <div key={`${entry.id}-res-${index}`}>
                        <span className={step.outcome.ok ? 'text-emerald-400' : 'text-rose-400'}>
                          {step.outcome.ok ? 'OK' : 'ERR'}
                        </span>{' '}
                        {step.tool}: {step.outcome.text.slice(0, 140)}
                      </div>
                    ))}
                  </div>
                ) : null}
              </div>
            ))}
          </section>
        ) : null}
      </div>
    </aside>
  );
}
