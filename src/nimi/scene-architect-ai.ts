import type {
  NimiLocalAppTextMessage,
  NimiLocalAppTextTurnEvent,
  NimiLocalAppTextTurnInput,
} from '@nimiplatform/sdk/app';
import {
  clampNumber,
  normalizeSceneObject,
  roundNumber,
  sanitizeHexColor,
} from '../scene3d/geometry';
import {
  GEOMETRY_KINDS,
  LIGHTING_PRESET_IDS,
  type LightingPresetId,
  type LightingTweaks,
  type SceneObject,
  type SceneProject,
} from '../scene3d/types';
import {
  guardNimiRuntime,
  isNimiConnectionRequiredResult,
  registerActiveNimiOperation,
  type NimiRequireRuntimeBlockedResult,
} from './runtime';

export const SCENE_ARCHITECT_SLOT_ID = 'scene_architect';

export const SAMPLE_3D_PROMPTS = [
  'A glowing Japanese torii gate with stone lanterns on a mossy island',
  'A modernist Bauhaus sculpture garden with brushed brass arches and reflecting pool',
  'A retro-futuristic orbital research station with glowing solar rings and crystal core',
] as const;

export const SAMPLE_ART_DIRECTIONS = [
  'Warm terracotta & brushed champagne brass gallery look with sunset rim light',
  'High-contrast bioluminescent cyberpunk studio with cyan/magenta emissive highlights',
  'Minimalist Nordic museum limestone & matte slate clay atmosphere',
] as const;

export interface GeneratedScenePlan {
  readonly sceneName: string;
  readonly description: string;
  readonly lightingPreset: LightingPresetId;
  readonly objects: readonly SceneObject[];
}

export interface MaterialPaletteAssignment {
  readonly objectId?: string;
  readonly objectName: string;
  readonly color: string;
  readonly metalness: number;
  readonly roughness: number;
  readonly emissive: string;
  readonly emissiveIntensity: number;
}

export interface ArtDirectionPlan {
  readonly paletteName: string;
  readonly rationale: string;
  readonly lightingPreset: LightingPresetId;
  readonly lightingTweaks: LightingTweaks;
  readonly materialAssignments: readonly MaterialPaletteAssignment[];
}

export type SceneGenerationOutcome =
  | {
      readonly status: 'completed';
      readonly plan: GeneratedScenePlan;
      readonly rawText: string;
    }
  | { readonly status: 'cancelled'; readonly partialText: string }
  | { readonly status: 'connection-required'; readonly blocked: NimiRequireRuntimeBlockedResult }
  | { readonly status: 'failed'; readonly message: string; readonly partialText: string };

export type ArtDirectionOutcome =
  | {
      readonly status: 'completed';
      readonly plan: ArtDirectionPlan;
      readonly rawText: string;
    }
  | { readonly status: 'cancelled'; readonly partialText: string }
  | { readonly status: 'connection-required'; readonly blocked: NimiRequireRuntimeBlockedResult }
  | { readonly status: 'failed'; readonly message: string; readonly partialText: string };

type RawStreamOutcome =
  | { readonly status: 'completed'; readonly text: string }
  | { readonly status: 'cancelled'; readonly partialText: string }
  | { readonly status: 'connection-required'; readonly blocked: NimiRequireRuntimeBlockedResult }
  | { readonly status: 'failed'; readonly message: string; readonly partialText: string };

async function runSceneArchitectTextStream(input: {
  readonly feature: string;
  readonly messages: NimiLocalAppTextMessage[];
  readonly temperature?: number;
  readonly maxTokens?: number;
  readonly signal?: AbortSignal;
  readonly onDelta?: (delta: string, accumulated: string) => void;
}): Promise<RawStreamOutcome> {
  const guard = await guardNimiRuntime({
    feature: input.feature,
    action: 'ai',
    slotId: SCENE_ARCHITECT_SLOT_ID,
  });
  if (!guard.ok) {
    return { status: 'connection-required', blocked: guard };
  }

  const scope = guard.scope;
  if (scope.signal.aborted || input.signal?.aborted) {
    return { status: 'cancelled', partialText: '' };
  }

  let cancelled = false;
  let streamCancel: (() => Promise<void>) | null = null;
  const triggerCancel = () => {
    if (cancelled) return;
    cancelled = true;
    void streamCancel?.().catch(() => undefined);
  };

  const unregister = registerActiveNimiOperation(triggerCancel);
  const onCallerAbort = () => triggerCancel();
  const onScopeAbort = () => triggerCancel();
  input.signal?.addEventListener('abort', onCallerAbort, { once: true });
  scope.signal.addEventListener('abort', onScopeAbort, { once: true });

  let accumulated = '';
  let sawTerminal = false;

  try {
    const turnInput: NimiLocalAppTextTurnInput = {
      selection: { slotId: SCENE_ARCHITECT_SLOT_ID },
      messages: input.messages,
      ...(input.temperature !== undefined ? { temperature: input.temperature } : {}),
      ...(input.maxTokens !== undefined ? { maxTokens: input.maxTokens } : {}),
    };

    const stream = await scope.client.ai.text.streamTurn(turnInput);
    streamCancel = () => stream.cancel();

    if (cancelled || scope.signal.aborted || input.signal?.aborted) {
      await stream.cancel().catch(() => undefined);
      return { status: 'cancelled', partialText: accumulated };
    }

    for await (const event of stream as AsyncIterable<NimiLocalAppTextTurnEvent>) {
      if (cancelled || scope.signal.aborted || input.signal?.aborted) {
        await stream.cancel().catch(() => undefined);
        return { status: 'cancelled', partialText: accumulated };
      }
      if (event.type === 'delta') {
        accumulated += event.text;
        input.onDelta?.(event.text, accumulated);
      } else if (event.type === 'completed') {
        sawTerminal = true;
        return { status: 'completed', text: accumulated };
      } else if (event.type === 'failed') {
        sawTerminal = true;
        const message = event.actionHint
          ? `${event.reasonCode}: ${event.actionHint}`
          : `AI generation failed (${event.reasonCode})`;
        return { status: 'failed', message, partialText: accumulated };
      }
    }

    if (!sawTerminal) {
      if (cancelled) {
        return { status: 'cancelled', partialText: accumulated };
      }
      if (accumulated.trim().length > 0) {
        return { status: 'completed', text: accumulated };
      }
      return {
        status: 'failed',
        message: 'Stream ended before returning scene JSON.',
        partialText: accumulated,
      };
    }

    return { status: 'completed', text: accumulated };
  } catch (error) {
    if (cancelled || scope.signal.aborted || input.signal?.aborted) {
      return { status: 'cancelled', partialText: accumulated };
    }
    if (isNimiConnectionRequiredResult(error)) {
      return { status: 'connection-required', blocked: error };
    }
    return {
      status: 'failed',
      message: error instanceof Error ? error.message : String(error),
      partialText: accumulated,
    };
  } finally {
    unregister();
    input.signal?.removeEventListener('abort', onCallerAbort);
    scope.signal.removeEventListener('abort', onScopeAbort);
  }
}

export function extractJsonValue(rawText: string): unknown {
  const fencedMatches = [...rawText.matchAll(/```(?:json)?\s*([\s\S]*?)```/gi)];
  for (const match of fencedMatches) {
    const body = match[1]?.trim();
    if (!body) continue;
    try {
      return JSON.parse(body);
    } catch {
      // Try next code fence.
    }
  }

  const trimmed = rawText.trim();
  const objStart = trimmed.indexOf('{');
  const arrStart = trimmed.indexOf('[');
  const candidates: string[] = [];

  if (objStart >= 0 && trimmed.lastIndexOf('}') > objStart) {
    candidates.push(trimmed.slice(objStart, trimmed.lastIndexOf('}') + 1));
  }
  if (arrStart >= 0 && trimmed.lastIndexOf(']') > arrStart) {
    candidates.push(trimmed.slice(arrStart, trimmed.lastIndexOf(']') + 1));
  }
  candidates.sort((a, b) => b.length - a.length);

  for (const candidate of candidates) {
    try {
      return JSON.parse(candidate);
    } catch {
      // Continue trying fallback candidates.
    }
  }

  return null;
}

function resolveLightingPreset(raw: unknown, fallback: LightingPresetId = 'studio-day'): LightingPresetId {
  if (typeof raw !== 'string') return fallback;
  const cleaned = raw.trim().toLowerCase().replace(/\s+/g, '-');
  if ((LIGHTING_PRESET_IDS as readonly string[]).includes(cleaned)) {
    return cleaned as LightingPresetId;
  }
  if (cleaned.includes('neon') || cleaned.includes('cyber') || cleaned.includes('night')) {
    return 'neon-cyber';
  }
  if (cleaned.includes('sunset') || cleaned.includes('warm') || cleaned.includes('dusk') || cleaned.includes('golden')) {
    return 'sunset-warm';
  }
  if (cleaned.includes('clay') || cleaned.includes('mono') || cleaned.includes('maquette')) {
    return 'clay-render';
  }
  return fallback;
}

export function buildProceduralSceneMessages(input: {
  readonly prompt: string;
  readonly preferredPreset?: LightingPresetId;
}): NimiLocalAppTextMessage[] {
  const systemPrompt = [
    'You are the 3D New Era AI Procedural Scene Architect.',
    'Convert the user description into a cohesive, architectural-quality 3D diorama built from parametric Three.js meshes.',
    'Coordinate system: Y-up, ground plane at Y = 0. Keep all objects grounded or deliberately floating within [-8, 8] X/Z and [0, 8] Y.',
    `Allowed geometry values ONLY: ${GEOMETRY_KINDS.join(', ')}.`,
    `Allowed lightingPreset values ONLY: ${LIGHTING_PRESET_IDS.join(', ')}.`,
    'Generate between 6 and 16 thoughtfully proportioned meshes with rich PBR colors, metalness (0..1), roughness (0.08..0.95), and selective emissive glow for lanterns, screens, or crystals.',
    'Respond ONLY with valid JSON matching this exact schema (no markdown prose outside JSON):',
    '{',
    '  "sceneName": "Short evocative title",',
    '  "description": "One-sentence architectural summary",',
    '  "lightingPreset": "sunset-warm",',
    '  "objects": [',
    '    {',
    '      "name": "Torii Pillar Left",',
    '      "geometry": "cylinder",',
    '      "position": [-1.2, 1.4, 0],',
    '      "rotation": [0, 0, 0],',
    '      "scale": [0.35, 2.4, 0.35],',
    '      "color": "#c93b2b",',
    '      "metalness": 0.12,',
    '      "roughness": 0.45,',
    '      "emissive": "#000000",',
    '      "emissiveIntensity": 0,',
    '      "wireframe": false',
    '    }',
    '  ]',
    '}',
  ].join('\n');

  const userLines = [
    `3D Scene Prompt: ${input.prompt.trim()}`,
    input.preferredPreset
      ? `Suggested Lighting Mood: ${input.preferredPreset} (you may adjust if another preset fits better)`
      : '',
  ].filter(Boolean);

  return [
    { role: 'system', text: systemPrompt },
    { role: 'user', text: userLines.join('\n') },
  ];
}

export function parseGeneratedSceneOutput(
  rawText: string,
  fallbackName = 'AI Generated 3D Scene',
): GeneratedScenePlan | null {
  const parsed = extractJsonValue(rawText);
  if (!parsed) return null;

  let rawObjects: unknown[] = [];
  let sceneName = fallbackName;
  let description = 'Procedurally generated parametric 3D scene.';
  let lightingPreset: LightingPresetId = 'studio-day';

  if (Array.isArray(parsed)) {
    rawObjects = parsed;
  } else if (typeof parsed === 'object') {
    const rec = parsed as Record<string, unknown>;
    if (Array.isArray(rec.objects)) {
      rawObjects = rec.objects;
    } else if (Array.isArray(rec.meshes)) {
      rawObjects = rec.meshes;
    } else if (Array.isArray(rec.scene)) {
      rawObjects = rec.scene;
    }

    if (typeof rec.sceneName === 'string' && rec.sceneName.trim()) {
      sceneName = rec.sceneName.trim().slice(0, 80);
    } else if (typeof rec.name === 'string' && rec.name.trim()) {
      sceneName = rec.name.trim().slice(0, 80);
    }

    if (typeof rec.description === 'string' && rec.description.trim()) {
      description = rec.description.trim().slice(0, 220);
    }

    lightingPreset = resolveLightingPreset(rec.lightingPreset ?? rec.lighting ?? rec.mood);
  }

  const objects: SceneObject[] = [];
  for (let i = 0; i < rawObjects.length && objects.length < 48; i += 1) {
    const item = rawObjects[i];
    if (!item || typeof item !== 'object' || Array.isArray(item)) continue;
    const rec = item as Record<string, unknown>;
    // Ensure we have at least a name, geometry/type, position, or color to accept the entry
    if (
      rec.geometry === undefined &&
      rec.type === undefined &&
      rec.kind === undefined &&
      rec.position === undefined &&
      rec.transform === undefined
    ) {
      continue;
    }
    objects.push(normalizeSceneObject(rec, objects.length));
  }

  if (objects.length === 0) {
    return null;
  }

  return {
    sceneName,
    description,
    lightingPreset,
    objects,
  };
}

export function buildArtDirectionMessages(input: {
  readonly project: SceneProject;
  readonly directionPrompt: string;
}): NimiLocalAppTextMessage[] {
  const objectDigest = input.project.objects.slice(0, 24).map((obj) => ({
    id: obj.id,
    name: obj.name,
    geometry: obj.geometry,
    color: obj.material.color,
    metalness: obj.material.metalness,
    roughness: obj.material.roughness,
  }));

  const systemPrompt = [
    'You are the 3D New Era AI Lighting & Material Art Director.',
    'Design a cohesive PBR material palette and 3-point studio lighting adjustment for the user’s existing 3D scene.',
    `Allowed lightingPreset values: ${LIGHTING_PRESET_IDS.join(', ')}.`,
    'Provide material assignments referencing each existing object by its exact "objectId" and "objectName".',
    'Respond ONLY with valid JSON matching this exact schema:',
    '{',
    '  "paletteName": "Short evocative look-dev name",',
    '  "rationale": "One-sentence explanation of the color & lighting hierarchy",',
    '  "lightingPreset": "sunset-warm",',
    '  "lightingTweaks": {',
    '    "background": "#1f1a19",',
    '    "ambientColor": "#b89b8a",',
    '    "ambientIntensity": 0.7,',
    '    "keyColor": "#ffaa6b",',
    '    "keyIntensity": 2.3,',
    '    "rimColor": "#7f96ff",',
    '    "rimIntensity": 1.25',
    '  },',
    '  "materialAssignments": [',
    '    {',
    '      "objectId": "exact_id_from_scene",',
    '      "objectName": "Object Name",',
    '      "color": "#c97a54",',
    '      "metalness": 0.18,',
    '      "roughness": 0.52,',
    '      "emissive": "#000000",',
    '      "emissiveIntensity": 0',
    '    }',
    '  ]',
    '}',
  ].join('\n');

  const userPrompt = [
    `Active Scene: ${input.project.name} (current lighting: ${input.project.lightingPreset})`,
    `Art Direction Brief: ${input.directionPrompt.trim() || 'Elevate contrast, cohesive architectural PBR materials, and expressive 3-point studio lighting.'}`,
    'Scene Objects JSON:',
    JSON.stringify(objectDigest),
  ].join('\n');

  return [
    { role: 'system', text: systemPrompt },
    { role: 'user', text: userPrompt },
  ];
}

export function parseArtDirectionOutput(
  rawText: string,
  activeObjects: readonly SceneObject[],
): ArtDirectionPlan | null {
  const parsed = extractJsonValue(rawText);
  if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
    return null;
  }

  const rec = parsed as Record<string, unknown>;
  const paletteName =
    typeof rec.paletteName === 'string' && rec.paletteName.trim()
      ? rec.paletteName.trim().slice(0, 80)
      : 'Curated Studio Palette';
  const rationale =
    typeof rec.rationale === 'string' && rec.rationale.trim()
      ? rec.rationale.trim().slice(0, 260)
      : 'Cohesive PBR roughness/metalness contrast paired with balanced 3-point studio lighting.';
  const lightingPreset = resolveLightingPreset(rec.lightingPreset ?? rec.mood, 'studio-day');

  const rawTweaks =
    rec.lightingTweaks && typeof rec.lightingTweaks === 'object' && !Array.isArray(rec.lightingTweaks)
      ? (rec.lightingTweaks as Record<string, unknown>)
      : {};

  const lightingTweaks: LightingTweaks = {
    ...(typeof rawTweaks.background === 'string'
      ? { background: sanitizeHexColor(rawTweaks.background, '#ece7dc') }
      : {}),
    ...(typeof rawTweaks.ambientColor === 'string'
      ? { ambientColor: sanitizeHexColor(rawTweaks.ambientColor, '#ffffff') }
      : {}),
    ...(typeof rawTweaks.ambientIntensity === 'number'
      ? { ambientIntensity: roundNumber(clampNumber(rawTweaks.ambientIntensity, 0.1, 2.5), 2) }
      : {}),
    ...(typeof rawTweaks.keyColor === 'string'
      ? { keyColor: sanitizeHexColor(rawTweaks.keyColor, '#fff4e4') }
      : {}),
    ...(typeof rawTweaks.keyIntensity === 'number'
      ? { keyIntensity: roundNumber(clampNumber(rawTweaks.keyIntensity, 0.2, 4.5), 2) }
      : {}),
    ...(typeof rawTweaks.rimColor === 'string'
      ? { rimColor: sanitizeHexColor(rawTweaks.rimColor, '#8faeff') }
      : {}),
    ...(typeof rawTweaks.rimIntensity === 'number'
      ? { rimIntensity: roundNumber(clampNumber(rawTweaks.rimIntensity, 0, 4.0), 2) }
      : {}),
    ...(typeof rawTweaks.fillColor === 'string'
      ? { fillColor: sanitizeHexColor(rawTweaks.fillColor, '#e0e7ff') }
      : {}),
    ...(typeof rawTweaks.fillIntensity === 'number'
      ? { fillIntensity: roundNumber(clampNumber(rawTweaks.fillIntensity, 0, 3.0), 2) }
      : {}),
  };

  const rawAssignments = Array.isArray(rec.materialAssignments)
    ? rec.materialAssignments
    : Array.isArray(rec.materials)
      ? rec.materials
      : [];

  const materialAssignments: MaterialPaletteAssignment[] = [];
  for (let i = 0; i < rawAssignments.length && materialAssignments.length < 48; i += 1) {
    const entry = rawAssignments[i];
    if (!entry || typeof entry !== 'object' || Array.isArray(entry)) continue;
    const item = entry as Record<string, unknown>;
    const objectId =
      typeof item.objectId === 'string' && item.objectId.trim()
        ? item.objectId.trim()
        : typeof item.id === 'string' && item.id.trim()
          ? item.id.trim()
          : undefined;
    const fallbackObj = activeObjects[i];
    const objectName =
      typeof item.objectName === 'string' && item.objectName.trim()
        ? item.objectName.trim()
        : typeof item.name === 'string' && item.name.trim()
          ? item.name.trim()
          : fallbackObj?.name ?? `Mesh ${i + 1}`;
    materialAssignments.push({
      ...(objectId ? { objectId } : {}),
      objectName,
      color: sanitizeHexColor(item.color, '#c8bfa9'),
      metalness: roundNumber(
        clampNumber(
          typeof item.metalness === 'number' ? item.metalness : Number(item.metalness ?? 0.2),
          0,
          1,
        ),
        2,
      ),
      roughness: roundNumber(
        clampNumber(
          typeof item.roughness === 'number' ? item.roughness : Number(item.roughness ?? 0.5),
          0.04,
          1,
        ),
        2,
      ),
      emissive: sanitizeHexColor(item.emissive, '#000000'),
      emissiveIntensity: roundNumber(
        clampNumber(
          typeof item.emissiveIntensity === 'number'
            ? item.emissiveIntensity
            : Number(item.emissiveIntensity ?? 0),
          0,
          4,
        ),
        2,
      ),
    });
  }

  if (materialAssignments.length === 0 && Object.keys(lightingTweaks).length === 0) {
    return null;
  }

  return {
    paletteName,
    rationale,
    lightingPreset,
    lightingTweaks,
    materialAssignments,
  };
}

export function applyArtDirectionToProject(
  project: SceneProject,
  plan: ArtDirectionPlan,
  nowIso = new Date().toISOString(),
): SceneProject {
  const byId = new Map<string, MaterialPaletteAssignment>();
  const byName = new Map<string, MaterialPaletteAssignment>();

  for (const assignment of plan.materialAssignments) {
    if (assignment.objectId) {
      byId.set(assignment.objectId, assignment);
    }
    byName.set(assignment.objectName.toLowerCase(), assignment);
  }

  const nextObjects = project.objects.map((obj, idx) => {
    const match =
      byId.get(obj.id) ??
      byName.get(obj.name.toLowerCase()) ??
      (plan.materialAssignments.length > 0
        ? plan.materialAssignments[idx % plan.materialAssignments.length]
        : undefined);

    if (!match) return obj;
    return {
      ...obj,
      material: {
        ...obj.material,
        color: match.color,
        metalness: match.metalness,
        roughness: match.roughness,
        emissive: match.emissive,
        emissiveIntensity: match.emissiveIntensity,
      },
    };
  });

  return {
    ...project,
    lightingPreset: plan.lightingPreset,
    customLighting: {
      ...project.customLighting,
      ...plan.lightingTweaks,
    },
    objects: nextObjects,
    updatedAt: nowIso,
  };
}

export async function streamGenerate3dScene(input: {
  readonly prompt: string;
  readonly preferredPreset?: LightingPresetId;
  readonly signal?: AbortSignal;
  readonly onDelta?: (delta: string, accumulated: string) => void;
}): Promise<SceneGenerationOutcome> {
  const messages = buildProceduralSceneMessages(input);
  const result = await runSceneArchitectTextStream({
    feature: 'AI 3D Procedural Scene Generator',
    messages,
    temperature: 0.65,
    maxTokens: 2000,
    signal: input.signal,
    onDelta: input.onDelta,
  });

  if (result.status !== 'completed') return result;

  const plan = parseGeneratedSceneOutput(result.text, 'AI Procedural 3D Scene');
  if (!plan) {
    return {
      status: 'failed',
      message: 'Could not parse valid 3D mesh JSON from model response. Try refining your prompt.',
      partialText: result.text,
    };
  }

  return {
    status: 'completed',
    plan,
    rawText: result.text,
  };
}

export async function streamArtDirectionPalette(input: {
  readonly project: SceneProject;
  readonly directionPrompt: string;
  readonly signal?: AbortSignal;
  readonly onDelta?: (delta: string, accumulated: string) => void;
}): Promise<ArtDirectionOutcome> {
  const messages = buildArtDirectionMessages(input);
  const result = await runSceneArchitectTextStream({
    feature: 'AI Lighting & Material Art Director',
    messages,
    temperature: 0.55,
    maxTokens: 1600,
    signal: input.signal,
    onDelta: input.onDelta,
  });

  if (result.status !== 'completed') return result;

  const plan = parseArtDirectionOutput(result.text, input.project.objects);
  if (!plan) {
    return {
      status: 'failed',
      message: 'Could not parse material palette and lighting tweaks from model output.',
      partialText: result.text,
    };
  }

  return {
    status: 'completed',
    plan,
    rawText: result.text,
  };
}
