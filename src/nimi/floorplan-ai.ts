import type {
  NewEraAgentToolSpec,
  NewEraEngineBridge,
  NewEraProjectSummary,
  NewEraToolOutcome,
} from '../wasm/newera-bridge';
import {
  getAccountEpoch,
  guardNimiRuntime,
  isNimiConnectionRequiredResult,
  registerActiveNimiOperation,
} from './runtime';

export const SCENE_ARCHITECT_SLOT_ID = 'scene_architect';

const BLOCKED_AGENT_TOOLS = new Set(['file', 'export']);

export interface ProposedCadToolCall {
  readonly tool: string;
  readonly args: Record<string, unknown>;
}

export interface FloorPlanAiProposal {
  readonly summary: string;
  readonly toolCalls: readonly ProposedCadToolCall[];
}

export type FloorPlanAiResult =
  | { readonly status: 'ok'; readonly proposal: FloorPlanAiProposal }
  | { readonly status: 'connection-required'; readonly reason: string; readonly prompted: boolean }
  | { readonly status: 'stale' }
  | { readonly status: 'aborted' }
  | { readonly status: 'error'; readonly message: string };

export interface AppliedToolStep {
  readonly tool: string;
  readonly args: Record<string, unknown>;
  readonly outcome: NewEraToolOutcome;
}

function extractJsonObject(raw: string): string {
  const trimmed = raw.trim();
  const fenced = /```(?:json)?\s*([\s\S]*?)```/iu.exec(trimmed);
  const candidate = fenced?.[1]?.trim() ?? trimmed;
  const start = candidate.indexOf('{');
  const end = candidate.lastIndexOf('}');
  if (start >= 0 && end > start) {
    return candidate.slice(start, end + 1);
  }
  return candidate;
}

export function parseFloorPlanProposal(
  rawText: string,
  allowedToolNames: ReadonlySet<string>,
): FloorPlanAiProposal {
  const jsonText = extractJsonObject(rawText);
  let parsed: unknown;
  try {
    parsed = JSON.parse(jsonText);
  } catch {
    return {
      summary: rawText.trim() || 'Received architectural advice without structured tool calls.',
      toolCalls: [],
    };
  }

  if (!parsed || typeof parsed !== 'object') {
    throw new Error('Model returned an invalid architectural proposal payload.');
  }

  const record = parsed as Record<string, unknown>;
  const summary =
    typeof record.summary === 'string' && record.summary.trim().length > 0
      ? record.summary.trim()
      : 'Proposed architectural floor-plan edits.';

  const rawCalls = Array.isArray(record.toolCalls) ? record.toolCalls : [];
  const toolCalls: ProposedCadToolCall[] = [];

  for (const item of rawCalls) {
    if (!item || typeof item !== 'object') continue;
    const entry = item as Record<string, unknown>;
    const tool = typeof entry.tool === 'string' ? entry.tool.trim() : '';
    if (!tool || BLOCKED_AGENT_TOOLS.has(tool)) continue;
    if (allowedToolNames.size > 0 && !allowedToolNames.has(tool)) continue;
    const args =
      entry.args && typeof entry.args === 'object' && !Array.isArray(entry.args)
        ? (entry.args as Record<string, unknown>)
        : {};
    toolCalls.push({ tool, args });
  }

  return { summary, toolCalls };
}

function buildCompactToolReference(tools: readonly NewEraAgentToolSpec[]): string {
  const priority = new Set(['home', 'create', 'place', 'layout', 'modify', 'delete', 'catalog']);
  const selected = tools.filter(
    (t) => !BLOCKED_AGENT_TOOLS.has(t.name) && (priority.has(t.name) || tools.length <= 12),
  );
  return selected
    .slice(0, 12)
    .map((t) => `- ${t.name}: ${t.description.slice(0, 160)}`)
    .join('\n');
}

export async function generateFloorPlanProposal(
  prompt: string,
  projectSummary: NewEraProjectSummary,
  availableTools: readonly NewEraAgentToolSpec[],
): Promise<FloorPlanAiResult> {
  const cleanPrompt = prompt.trim();
  if (!cleanPrompt) {
    return { status: 'error', message: 'Enter an architectural request first.' };
  }

  const capturedEpoch = getAccountEpoch();
  const runtimeResult = await guardNimiRuntime({
    feature: 'AI Floor-Plan Architect',
    action: 'ai',
    slotId: SCENE_ARCHITECT_SLOT_ID,
  });

  if (getAccountEpoch() !== capturedEpoch) {
    return { status: 'stale' };
  }

  if (isNimiConnectionRequiredResult(runtimeResult)) {
    return {
      status: 'connection-required',
      reason: runtimeResult.reason,
      prompted: runtimeResult.prompted,
    };
  }

  const { scope } = runtimeResult;
  if (scope.signal.aborted) {
    return { status: 'aborted' };
  }

  let aborted = false;
  let cancelCalled = false;
  let activeCancel: (() => Promise<void>) | null = null;
  const cancelOnce = () => {
    if (cancelCalled || !activeCancel) return Promise.resolve();
    cancelCalled = true;
    return activeCancel().catch(() => {});
  };
  const triggerAbort = () => {
    aborted = true;
    void cancelOnce();
  };

  scope.signal.addEventListener('abort', triggerAbort, { once: true });
  const unregister = registerActiveNimiOperation(triggerAbort);

  try {
    const allowedNames = new Set(
      availableTools.map((t) => t.name).filter((name) => !BLOCKED_AGENT_TOOLS.has(name)),
    );

    const systemPrompt = [
      'You are the 3D New Era AI Architectural Floor-Plan Assistant.',
      'Return ONLY a JSON object with shape: { "summary": string, "toolCalls": [{ "tool": string, "args": object }] }.',
      'Only call supported newera-agent CAD tools listed below. Coordinates and dimensions are in centimeters (cm).',
      'Example create wall call: { "tool": "create", "args": { "walls": [{ "pts": [[100, 100], [350, 100]] }] } }.',
      'Never request file system or export tools.',
      '',
      'Available CAD tools:',
      buildCompactToolReference(availableTools),
    ].join('\n');

    const userInput = [
      `Active .newera project: ${projectSummary.name}`,
      `Counts: ${projectSummary.roomCount} rooms, ${projectSummary.wallCount} walls, ${projectSummary.furnitureCount} furniture/openings, total area ${projectSummary.totalAreaM2} m².`,
      `Rooms: ${JSON.stringify(projectSummary.rooms.slice(0, 16))}`,
      `Sample furniture: ${JSON.stringify(projectSummary.furniture.slice(0, 20))}`,
      '',
      `User request: ${cleanPrompt}`,
    ].join('\n');

    const subscription = await scope.client.ai.text.streamTurn({
      selection: { slotId: SCENE_ARCHITECT_SLOT_ID },
      messages: [
        { role: 'system', text: systemPrompt },
        { role: 'user', text: userInput },
      ],
      temperature: 0.2,
      maxTokens: 1400,
    });

    activeCancel = subscription.cancel;

    if (aborted || scope.signal.aborted || getAccountEpoch() !== capturedEpoch) {
      await cancelOnce();
      return getAccountEpoch() !== capturedEpoch ? { status: 'stale' } : { status: 'aborted' };
    }

    let text = '';
    for await (const event of subscription) {
      if (getAccountEpoch() !== capturedEpoch) {
        await cancelOnce();
        return { status: 'stale' };
      }
      if (aborted || scope.signal.aborted) {
        await cancelOnce();
        return { status: 'aborted' };
      }
      if (event.type === 'delta') {
        text += event.text;
      } else if (event.type === 'failed') {
        return {
          status: 'error',
          message: event.actionHint || event.reasonCode || 'AI generation failed.',
        };
      }
    }

    if (getAccountEpoch() !== capturedEpoch) {
      return { status: 'stale' };
    }
    if (aborted || scope.signal.aborted) {
      return { status: 'aborted' };
    }

    const proposal = parseFloorPlanProposal(text, allowedNames);
    return { status: 'ok', proposal };
  } catch (error) {
    if (getAccountEpoch() !== capturedEpoch) {
      return { status: 'stale' };
    }
    if (aborted || scope.signal.aborted) {
      return { status: 'aborted' };
    }
    const message = error instanceof Error ? error.message : String(error);
    return { status: 'error', message };
  } finally {
    unregister();
    scope.signal.removeEventListener('abort', triggerAbort);
  }
}

export function applyProposalToEngine(
  bridge: NewEraEngineBridge,
  proposal: FloorPlanAiProposal,
): { readonly steps: readonly AppliedToolStep[]; readonly summary: NewEraProjectSummary } {
  const steps: AppliedToolStep[] = [];
  for (const call of proposal.toolCalls) {
    if (BLOCKED_AGENT_TOOLS.has(call.tool)) continue;
    const outcome = bridge.runAgentTool(call.tool, call.args);
    steps.push({
      tool: call.tool,
      args: call.args,
      outcome,
    });
  }
  return {
    steps,
    summary: bridge.getProjectSummary(),
  };
}
