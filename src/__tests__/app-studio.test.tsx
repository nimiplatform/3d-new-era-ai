import { act, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { NimiRequireRuntimeResult } from '@nimiplatform/app-shell';
import App from '../App';
import {
  resetLifecycleStateForTests,
  setRequireRuntimeOverride,
} from '../nimi/runtime';
import type { NewEraEngineBridge, NewEraProjectSummary } from '../wasm/newera-bridge';

function createFakeBridge(): NewEraEngineBridge {
  let summary: NewEraProjectSummary = {
    name: 'Apartamento Exemplo',
    revision: 1,
    wallCount: 14,
    roomCount: 5,
    furnitureCount: 19,
    levelCount: 1,
    totalAreaM2: 68.4,
    rooms: [{ id: 'r1', name: 'Sala', areaM2: 24.0 }],
    furniture: [],
  };

  return {
    getProjectSummary: () => summary,
    exportProjectBytes: () => new Uint8Array([80, 75, 3, 4, 20, 0]),
    loadProjectBytes: (name: string) => {
      summary = { ...summary, name, revision: summary.revision + 1 };
      return summary;
    },
    runAgentTool: () => {
      summary = { ...summary, revision: summary.revision + 1, furnitureCount: summary.furnitureCount + 1 };
      return { ok: true, text: 'Placed item', revision: summary.revision };
    },
    listAgentTools: () => [
      { name: 'place', description: 'Place furniture', inputSchema: {} },
    ],
  };
}

describe('3D New Era AI Studio App', () => {
  afterEach(() => {
    resetLifecycleStateForTests();
    document.querySelectorAll('nimi-shell').forEach((el) => el.remove());
  });

  it('mounts the real #newera canvas, opens the drawer, and preserves CAD work when revocation clears AI history', async () => {
    const shell = document.createElement('nimi-shell');
    document.body.appendChild(shell);

    const bridge = createFakeBridge();
    setRequireRuntimeOverride(async () => ({
      ok: true,
      scope: {
        viewKey: 'view-1',
        signal: new AbortController().signal,
        features: { modelSettings: true },
        client: {
          ai: {
            text: {
              streamTurn: vi.fn(async () => ({
                cancel: vi.fn(async () => {}),
                async *[Symbol.asyncIterator]() {
                  yield {
                    type: 'delta' as const,
                    sequence: '1',
                    traceId: 'trace-1',
                    itemIndex: 0,
                    text: JSON.stringify({
                      summary: 'Place a desk in the study corner',
                      toolCalls: [{ tool: 'place', args: { catalog: 'desk', x: 100, y: 120 } }],
                    }),
                  };
                  yield {
                    type: 'completed' as const,
                    sequence: '2',
                    traceId: 'trace-1',
                    finishReason: 'stop' as const,
                  };
                },
              })),
            },
          },
        },
      },
    } as unknown as NimiRequireRuntimeResult));

    const user = userEvent.setup();
    render(<App bootEngine={async () => bridge} />);

    const canvas = screen.getByLabelText(/3D New Era AI Architectural 2D\/3D CAD Viewport/i);
    expect(canvas.id).toBe('newera');

    await user.click(screen.getByRole('button', { name: /AI Architect & \.newera/i }));
    await waitFor(() => {
      expect(screen.getByText('Apartamento Exemplo')).toBeInTheDocument();
    });

    await user.type(screen.getByPlaceholderText(/Add a study desk/i), 'Add a study desk');
    await user.click(screen.getByRole('button', { name: /Propose CAD Edits/i }));

    await waitFor(() => {
      expect(screen.getByText('Place a desk in the study corner')).toBeInTheDocument();
    });

    // Revocation clears account-bound AI proposal history while keeping the active CAD project intact.
    await act(async () => {
      shell.dispatchEvent(new CustomEvent('nimi:revoked', { detail: { reasonCode: 'SESSION_REVOKED' } }));
    });

    await waitFor(() => {
      expect(screen.queryByText('Place a desk in the study corner')).not.toBeInTheDocument();
    });
    expect(screen.getByText('Apartamento Exemplo')).toBeInTheDocument();
  });
});
