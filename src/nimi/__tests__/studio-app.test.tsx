import { act, fireEvent, render, screen, waitFor } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import App from '../../App';
import { SCENE3D_STORAGE_KEY } from '../../scene3d/storage';
import {
  NIMI_CONNECTION_REQUIRED_REASON_CODE,
  setRequireRuntimeOverride,
} from '../runtime';

describe('3D New Era AI studio end-to-end flows', () => {
  beforeEach(() => {
    window.localStorage.clear();
    document.body.innerHTML = '';
    const shell = document.createElement('nimi-shell');
    shell.setAttribute('app-id', 'io.github.nimiplatform.3d-new-era-ai');
    document.body.appendChild(shell);
  });

  afterEach(() => {
    setRequireRuntimeOverride(null);
    window.localStorage.clear();
  });

  it('opens offline in guest-preview with viewport, starter showcase scene, and zero <nimi-model-pill> outside AI drawer', () => {
    render(<App />);

    expect(screen.getByTestId('scene3d-viewport')).toBeInTheDocument();
    expect(screen.getByTestId('scene3d-object-list')).toBeInTheDocument();
    expect(screen.getByTestId('scene3d-object-count')).toHaveTextContent('12');
    expect(screen.getByTestId('scene3d-active-project-name')).toHaveTextContent(
      'Minimalist Architectural Pavilion',
    );
    // Clean WebGL fallback preview renders in jsdom without errors
    expect(screen.getByTestId('scene3d-fallback-svg')).toBeInTheDocument();
    // Strict non-intrusive rule: zero <nimi-model-pill> mounted before opening AI drawer
    expect(document.querySelector('nimi-model-pill')).toBeNull();
  });

  it('adds parametric boxes, edits object names, switches starter scenes, and persists to localStorage', () => {
    render(<App />);

    expect(screen.getByTestId('scene3d-object-count')).toHaveTextContent('12');
    fireEvent.click(screen.getByTestId('scene3d-add-box-btn'));
    expect(screen.getByTestId('scene3d-object-count')).toHaveTextContent('13');

    const nameInput = screen.getByTestId('scene3d-inspector-name-input');
    fireEvent.change(nameInput, { target: { value: 'Cantilevered Mezzanine' } });
    expect(screen.getByTestId('scene3d-object-list')).toHaveTextContent(
      'Cantilevered Mezzanine',
    );

    // Switch to Floating Crystal Observatory starter scene
    fireEvent.click(screen.getByTestId('scene3d-project-btn-proj_observatory'));
    expect(screen.getByTestId('scene3d-active-project-name')).toHaveTextContent(
      'Floating Crystal Observatory',
    );
    expect(screen.getByTestId('scene3d-object-count')).toHaveTextContent('10');

    const persisted = window.localStorage.getItem(SCENE3D_STORAGE_KEY);
    expect(persisted).toContain('Cantilevered Mezzanine');
  });

  it('exports Wavefront OBJ and GLB/GLTF cleanly on click', async () => {
    const createObjUrl = vi.fn().mockReturnValue('blob:mock-3d');
    const revokeObjUrl = vi.fn();
    const anchorClickSpy = vi
      .spyOn(HTMLAnchorElement.prototype, 'click')
      .mockImplementation(() => {});
    Object.defineProperty(URL, 'createObjectURL', {
      value: createObjUrl,
      writable: true,
    });
    Object.defineProperty(URL, 'revokeObjectURL', {
      value: revokeObjUrl,
      writable: true,
    });

    render(<App />);

    fireEvent.click(screen.getByTestId('scene3d-export-obj-btn'));
    expect(screen.getByTestId('scene3d-export-notice')).toHaveTextContent('.obj');

    fireEvent.click(screen.getByTestId('scene3d-export-gltf-btn'));
    await waitFor(() => {
      expect(screen.getByTestId('scene3d-export-notice')).toHaveTextContent(/\.gl(?:b|tf)/);
    });

    expect(createObjUrl).toHaveBeenCalledTimes(2);
    expect(anchorClickSpy).toHaveBeenCalledTimes(2);
    anchorClickSpy.mockRestore();
  });

  it('mounts <nimi-model-pill slot-id="scene_architect"> only inside AI drawer, generates a 3D scene, and loads it with 1 click', async () => {
    const generatedJson = JSON.stringify({
      sceneName: 'Torii Lantern Shrine',
      description: 'Vermilion Japanese torii gate with glowing stone lanterns on a mossy island.',
      lightingPreset: 'sunset-warm',
      objects: [
        {
          name: 'Moss Island',
          geometry: 'pedestal',
          position: [0, 0.4, 0],
          scale: [4.5, 0.8, 4.5],
          color: '#4f7349',
        },
        {
          name: 'Vermilion Torii Gate',
          geometry: 'arch',
          position: [0, 1.8, 0],
          scale: [2.4, 2.2, 0.9],
          color: '#c93829',
        },
        {
          name: 'Stone Lantern Left',
          geometry: 'sphere',
          position: [-1.5, 1.3, 1.1],
          scale: [0.45, 0.45, 0.45],
          color: '#ffe399',
          emissive: '#ffaa33',
          emissiveIntensity: 1.6,
        },
      ],
    });

    setRequireRuntimeOverride(async () => ({
      ok: true,
      scope: {
        signal: new AbortController().signal,
        client: {
          ai: {
            text: {
              streamTurn: async () => ({
                cancel: async () => {},
                async *[Symbol.asyncIterator]() {
                  yield { type: 'delta', text: generatedJson.slice(0, 40) };
                  yield { type: 'delta', text: generatedJson.slice(40) };
                  yield { type: 'completed' };
                },
              }),
            },
          },
        },
      } as never,
    }));

    render(<App />);
    expect(document.querySelector('nimi-model-pill')).toBeNull();

    fireEvent.click(screen.getByTestId('scene3d-open-ai-btn'));
    expect(screen.getByTestId('scene3d-ai-drawer')).toBeInTheDocument();

    const pill = document.querySelector('nimi-model-pill');
    expect(pill).not.toBeNull();
    expect(pill?.getAttribute('slot-id')).toBe('scene_architect');

    // Fill sample prompt and generate
    fireEvent.click(screen.getByTestId('scene3d-ai-sample-btn'));
    const input = screen.getByTestId('scene3d-ai-prompt-input') as HTMLTextAreaElement;
    expect(input.value).toContain('torii gate');

    fireEvent.click(screen.getByTestId('scene3d-ai-generate-btn'));
    await waitFor(() => {
      expect(screen.getByTestId('scene3d-ai-apply-btn')).toBeInTheDocument();
    });

    fireEvent.click(screen.getByTestId('scene3d-ai-apply-btn'));
    expect(screen.getByTestId('scene3d-active-project-name')).toHaveTextContent(
      'Torii Lantern Shrine',
    );
    expect(screen.getByTestId('scene3d-object-count')).toHaveTextContent('3');
    expect(screen.getByTestId('scene3d-object-list')).toHaveTextContent(
      'Vermilion Torii Gate',
    );
  });

  it('surfaces scene3d-ai-error on unparseable model output and stays silent on connection-required blocks', async () => {
    // 1. Unparseable output displays scene3d-ai-error
    setRequireRuntimeOverride(async () => ({
      ok: true,
      scope: {
        signal: new AbortController().signal,
        client: {
          ai: {
            text: {
              streamTurn: async () => ({
                cancel: async () => {},
                async *[Symbol.asyncIterator]() {
                  yield { type: 'delta', text: 'Not valid 3D mesh JSON' };
                  yield { type: 'completed' };
                },
              }),
            },
          },
        },
      } as never,
    }));

    render(<App />);
    fireEvent.click(screen.getByTestId('scene3d-open-ai-btn'));
    fireEvent.click(screen.getByTestId('scene3d-ai-sample-btn'));
    fireEvent.click(screen.getByTestId('scene3d-ai-generate-btn'));

    await waitFor(() => {
      expect(screen.getByTestId('scene3d-ai-error')).toHaveTextContent('Could not parse');
    });

    // 2. connection-required cancels quietly so Nimi Center owns guidance
    setRequireRuntimeOverride(async () => ({
      ok: false,
      reason: 'disconnected',
      reasonCode: NIMI_CONNECTION_REQUIRED_REASON_CODE,
      prompted: true,
    }));

    fireEvent.click(screen.getByTestId('scene3d-ai-generate-btn'));
    await waitFor(() => {
      expect(screen.queryByTestId('scene3d-ai-error')).toBeNull();
    });
  });

  it('applies a Lighting & Material Art Director palette directly to the active scene', async () => {
    const artDirectionJson = JSON.stringify({
      paletteName: 'Noir Champagne Gallery',
      rationale: 'Warm champagne accents against deep architectural charcoal.',
      lightingPreset: 'sunset-warm',
      lightingTweaks: {
        background: '#1c1716',
        keyIntensity: 2.5,
      },
      materialAssignments: [
        {
          objectId: 'pav_plinth',
          objectName: 'Travertine Plinth',
          color: '#2b2726',
          metalness: 0.2,
          roughness: 0.55,
          emissive: '#000000',
          emissiveIntensity: 0,
        },
      ],
    });

    setRequireRuntimeOverride(async () => ({
      ok: true,
      scope: {
        signal: new AbortController().signal,
        client: {
          ai: {
            text: {
              streamTurn: async () => ({
                cancel: async () => {},
                async *[Symbol.asyncIterator]() {
                  yield { type: 'delta', text: artDirectionJson };
                  yield { type: 'completed' };
                },
              }),
            },
          },
        },
      } as never,
    }));

    render(<App />);
    fireEvent.click(screen.getByTestId('scene3d-open-ai-btn'));
    fireEvent.click(screen.getByTestId('scene3d-ai-tab-art'));
    fireEvent.click(screen.getByTestId('scene3d-ai-sample-btn'));
    fireEvent.click(screen.getByTestId('scene3d-ai-generate-btn'));

    await waitFor(() => {
      expect(screen.getByTestId('scene3d-ai-palette-preview')).toHaveTextContent(
        'Noir Champagne Gallery',
      );
    });

    fireEvent.click(screen.getByTestId('scene3d-ai-apply-btn'));
    expect(screen.getByTestId('scene3d-export-notice')).toHaveTextContent(
      'Noir Champagne Gallery',
    );
  });

  it('retains the active 3D scene and user edits across transient nimi:scope-change disconnects', () => {
    render(<App />);

    // Add a custom box to modify the live scene
    fireEvent.click(screen.getByTestId('scene3d-add-box-btn'));
    const nameInput = screen.getByTestId('scene3d-inspector-name-input');
    fireEvent.change(nameInput, { target: { value: 'Unsaved Tower Prototype' } });
    expect(screen.getByTestId('scene3d-object-count')).toHaveTextContent('13');

    // Dispatch transient disconnect event from <nimi-shell>
    const shell = document.querySelector('nimi-shell')!;
    act(() => {
      shell.dispatchEvent(
        new CustomEvent('nimi:scope-change', {
          detail: {
            scope: null,
            retained: true,
            reason: 'transient-disconnect',
          },
        }),
      );
    });

    // Active 3D scene and user edits MUST stay intact
    expect(screen.getByTestId('scene3d-object-count')).toHaveTextContent('13');
    expect(screen.getByTestId('scene3d-object-list')).toHaveTextContent(
      'Unsaved Tower Prototype',
    );
    expect(screen.getByTestId('scene3d-active-project-name')).toHaveTextContent(
      'Minimalist Architectural Pavilion',
    );
  });
});
