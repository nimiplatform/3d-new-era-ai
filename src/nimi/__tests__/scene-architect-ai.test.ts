import { describe, expect, it } from 'vitest';
import { createStarterProjects } from '../../scene3d/presets';
import {
  applyArtDirectionToProject,
  buildArtDirectionMessages,
  buildProceduralSceneMessages,
  parseArtDirectionOutput,
  parseGeneratedSceneOutput,
  SCENE_ARCHITECT_SLOT_ID,
} from '../scene-architect-ai';

describe('AI 3D Scene Architect parsers and clamping', () => {
  it('parses fenced JSON procedural 3D scenes and clamps out-of-range coordinates and materials', () => {
    const rawResponse = [
      'Here is your parametric Japanese Torii diorama:',
      '```json',
      JSON.stringify({
        sceneName: 'Glowing Torii Shrine Island',
        description: 'Vermilion torii gate with glowing stone lanterns on a mossy base.',
        lightingPreset: 'sunset-warm',
        objects: [
          {
            name: 'Mossy Island Plinth',
            geometry: 'pedestal',
            position: [0, 0.5, 0],
            rotation: [0, 0, 0],
            scale: [5, 0.8, 5],
            color: '#4c7046',
            metalness: 0.05,
            roughness: 0.9,
          },
          {
            name: 'Torii Gate Arch',
            geometry: 'torii',
            position: [0, 2.2, 0],
            rotation: [0, 0, 0],
            scale: [3.2, 2.8, 1.1],
            color: 'd93829',
            metalness: 4.5, // should clamp to 1
            roughness: -2, // should clamp to 0.04
            emissive: '#ff5233',
            emissiveIntensity: 8.5, // should clamp to 4
          },
          {
            name: 'Lantern Core',
            geometry: 'orb',
            position: [999, 1.5, -1.2], // x should clamp to 40
            scale: [0.0001, 0.35, 0.35], // x should clamp to 0.05
            color: '#ffdd99',
            emissive: '#ffaa33',
            emissiveIntensity: 2.1,
          },
        ],
      }),
      '```',
    ].join('\n');

    const plan = parseGeneratedSceneOutput(rawResponse);
    expect(plan).not.toBeNull();
    expect(plan?.sceneName).toBe('Glowing Torii Shrine Island');
    expect(plan?.lightingPreset).toBe('sunset-warm');
    expect(plan?.objects).toHaveLength(3);

    const arch = plan!.objects[1]!;
    expect(arch.geometry).toBe('arch');
    expect(arch.material.color).toBe('#d93829');
    expect(arch.material.metalness).toBe(1);
    expect(arch.material.roughness).toBe(0.04);
    expect(arch.material.emissiveIntensity).toBe(4);

    const lantern = plan!.objects[2]!;
    expect(lantern.geometry).toBe('sphere');
    expect(lantern.transform.position[0]).toBe(40);
    expect(lantern.transform.scale[0]).toBe(0.05);
  });

  it('accepts a bare JSON array of parametric meshes and caps object count to 48', () => {
    const manyMeshes = Array.from({ length: 60 }, (_, idx) => ({
      name: `Pillar ${idx + 1}`,
      geometry: 'pillar',
      position: [idx * 0.5, 1, 0],
      color: '#cbd5e1',
    }));

    const plan = parseGeneratedSceneOutput(JSON.stringify(manyMeshes), 'Colonade');
    expect(plan).not.toBeNull();
    expect(plan?.sceneName).toBe('Colonade');
    expect(plan?.objects).toHaveLength(48);
    expect(plan?.objects[0]?.geometry).toBe('cylinder');
  });

  it('returns null for unparseable or non-mesh model responses', () => {
    expect(parseGeneratedSceneOutput('Sorry, I cannot build that scene.')).toBeNull();
    expect(parseGeneratedSceneOutput(JSON.stringify({ objects: [{ foo: 'bar' }] }))).toBeNull();
  });

  it('parses Art Direction palettes and applies PBR materials + lighting tweaks immutably', () => {
    const [pavilion] = createStarterProjects();
    const rawPalette = JSON.stringify({
      paletteName: 'Obsidian & Champagne Brass',
      rationale: 'High-contrast nocturnal museum study with warm brass specular accents.',
      lightingPreset: 'neon-cyber',
      lightingTweaks: {
        background: '#101218',
        keyColor: '#ffd79a',
        keyIntensity: 2.6,
        rimColor: '#5c8dff',
        rimIntensity: 1.9,
      },
      materialAssignments: [
        {
          objectId: 'pav_plinth',
          objectName: 'Travertine Plinth',
          color: '#22252e',
          metalness: 0.25,
          roughness: 0.48,
          emissive: '#000000',
          emissiveIntensity: 0,
        },
        {
          objectId: 'pav_torus',
          objectName: 'Bronze Torus Sculpture',
          color: '#e6bd78',
          metalness: 0.95,
          roughness: 0.16,
          emissive: '#ffb84d',
          emissiveIntensity: 0.35,
        },
      ],
    });

    const plan = parseArtDirectionOutput(rawPalette, pavilion!.objects);
    expect(plan).not.toBeNull();
    expect(plan?.paletteName).toBe('Obsidian & Champagne Brass');
    expect(plan?.lightingPreset).toBe('neon-cyber');
    expect(plan?.lightingTweaks.keyIntensity).toBe(2.6);

    const updated = applyArtDirectionToProject(pavilion!, plan!, '2026-12-18T18:00:00.000Z');
    expect(updated.lightingPreset).toBe('neon-cyber');
    expect(updated.customLighting?.background).toBe('#101218');
    expect(updated.objects.find((o) => o.id === 'pav_plinth')?.material.color).toBe('#22252e');
    expect(updated.objects.find((o) => o.id === 'pav_torus')?.material.metalness).toBe(0.95);
    // Original project remained untouched
    expect(pavilion!.lightingPreset).toBe('studio-day');
  });

  it('builds grounded system + user messages referencing the scene_architect contract', () => {
    expect(SCENE_ARCHITECT_SLOT_ID).toBe('scene_architect');

    const sceneMessages = buildProceduralSceneMessages({
      prompt: 'A minimalist desert observatory',
      preferredPreset: 'sunset-warm',
    });
    expect(sceneMessages).toHaveLength(2);
    expect(sceneMessages[0]?.role).toBe('system');
    expect(sceneMessages[0]?.text).toContain('arch');
    expect(sceneMessages[0]?.text).toContain('pedestal');
    expect(sceneMessages[1]?.text).toContain('desert observatory');

    const [pavilion] = createStarterProjects();
    const artMessages = buildArtDirectionMessages({
      project: pavilion!,
      directionPrompt: 'Noir gallery lighting',
    });
    expect(artMessages).toHaveLength(2);
    expect(artMessages[1]?.text).toContain('pav_plinth');
    expect(artMessages[1]?.text).toContain('Noir gallery lighting');
  });

  it('rejects empty art direction JSON objects without tweaks or materials', () => {
    const [pavilion] = createStarterProjects();
    expect(parseArtDirectionOutput('{}', pavilion!.objects)).toBeNull();
    expect(parseArtDirectionOutput('plain prose only', pavilion!.objects)).toBeNull();
  });
});
