import { useEffect, useState } from 'react';
import { Sparkles } from 'lucide-react';
import {
  NimiArchitectDrawer,
  type ArchitectHistoryEntry,
} from './components/NimiArchitectDrawer';
import { startPassiveNimiLifecycleObserver } from './nimi/runtime';
import {
  bootNewEraWasm,
  type NewEraAgentToolSpec,
  type NewEraEngineBridge,
  type NewEraProjectSummary,
} from './wasm/newera-bridge';

interface AppProps {
  readonly bootEngine?: () => Promise<NewEraEngineBridge>;
}

export default function App({ bootEngine = () => bootNewEraWasm('newera') }: AppProps) {
  const [bridge, setBridge] = useState<NewEraEngineBridge | null>(null);
  const [summary, setSummary] = useState<NewEraProjectSummary | null>(null);
  const [tools, setTools] = useState<readonly NewEraAgentToolSpec[]>([]);
  const [bootError, setBootError] = useState<string | null>(null);
  const [drawerOpen, setDrawerOpen] = useState(false);
  const [history, setHistory] = useState<readonly ArchitectHistoryEntry[]>([]);

  useEffect(() => {
    const stopObserver = startPassiveNimiLifecycleObserver({
      onSessionReset: () => {
        // Clear account-bound private AI conversation history only.
        // Never wipe or alter the user's open .newera CAD floor plan or local recovery state.
        setHistory([]);
      },
    });
    return () => {
      stopObserver();
    };
  }, []);

  useEffect(() => {
    let active = true;
    void bootEngine()
      .then((engine) => {
        if (!active) return;
        setBridge(engine);
        try {
          setSummary(engine.getProjectSummary());
        } catch {
          // Summary can be refreshed on demand if document is still initializing.
        }
        try {
          setTools(engine.listAgentTools());
        } catch {
          setTools([]);
        }
      })
      .catch((error) => {
        if (!active) return;
        setBootError(error instanceof Error ? error.message : String(error));
      });
    return () => {
      active = false;
    };
  }, [bootEngine]);

  return (
    <main className="relative h-screen w-screen overflow-hidden bg-[#16181d]">
      <canvas
        id="newera"
        aria-label="3D New Era AI Architectural 2D/3D CAD Viewport"
        className="block h-full w-full touch-none select-none"
      />

      {!bridge && !bootError ? (
        <div
          id="loading"
          role="status"
          className="pointer-events-none fixed inset-0 z-10 flex items-center justify-center text-sm text-slate-400"
        >
          Loading 3D New Era AI WebAssembly CAD engine…
        </div>
      ) : null}

      {bootError ? (
        <div
          role="alert"
          className="fixed inset-0 z-20 flex flex-col items-center justify-center gap-3 bg-[#16181d] p-6 text-center text-slate-200"
        >
          <h1 className="text-base font-semibold">Could not start the 3D New Era AI CAD engine</h1>
          <p className="max-w-md text-xs text-slate-400">
            This studio requires WebAssembly with WebGPU or WebGL2 support.
          </p>
          <code className="max-w-lg break-words rounded bg-slate-900 px-3 py-2 text-[11px] text-rose-300">
            {bootError}
          </code>
        </div>
      ) : null}

      <button
        type="button"
        onClick={() => {
          if (bridge) {
            try {
              setSummary(bridge.getProjectSummary());
            } catch {
              // Keep last known summary.
            }
          }
          setDrawerOpen((prev) => !prev);
        }}
        className="fixed right-3 bottom-3 z-30 inline-flex items-center gap-1.5 rounded-full border border-slate-700/90 bg-slate-950/90 px-3.5 py-2 text-xs font-medium text-slate-100 shadow-lg backdrop-blur hover:border-amber-400/70 hover:bg-slate-900"
      >
        <Sparkles className="h-3.5 w-3.5 text-amber-400" />
        AI Architect &amp; .newera
      </button>

      <NimiArchitectDrawer
        open={drawerOpen}
        onClose={() => setDrawerOpen(false)}
        bridge={bridge}
        summary={summary}
        tools={tools}
        history={history}
        onHistoryChange={setHistory}
        onSummaryUpdated={setSummary}
      />
    </main>
  );
}
