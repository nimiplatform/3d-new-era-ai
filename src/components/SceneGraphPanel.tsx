import {
  Copy,
  Eye,
  EyeOff,
  FolderPlus,
  Layers,
  Plus,
  RotateCcw,
  Trash2,
} from 'lucide-react';
import {
  GEOMETRY_KINDS,
  GEOMETRY_LABELS,
  type GeometryKind,
  type SceneObject,
  type SceneProject,
} from '../scene3d/types';

interface SceneGraphPanelProps {
  readonly projects: readonly SceneProject[];
  readonly activeProject: SceneProject;
  readonly selectedObjectId: string | null;
  readonly onSelectObject: (id: string) => void;
  readonly onAddObject: (kind: GeometryKind) => void;
  readonly onDuplicateObject: (id: string) => void;
  readonly onToggleVisibility: (id: string) => void;
  readonly onDeleteObject: (id: string) => void;
  readonly onSelectProject: (projectId: string) => void;
  readonly onCreateProject: () => void;
  readonly onDuplicateProject: () => void;
  readonly onDeleteProject: (projectId: string) => void;
  readonly onResetStarters: () => void;
}

const SHORT_GEOM_LABELS: Record<GeometryKind, string> = {
  box: 'Box',
  sphere: 'Sphere',
  cylinder: 'Cylinder',
  cone: 'Cone',
  torus: 'Torus',
  torusKnot: 'Knot',
  icosahedron: 'Crystal',
  arch: 'Arch',
  pedestal: 'Pedestal',
};

export function SceneGraphPanel({
  projects,
  activeProject,
  selectedObjectId,
  onSelectObject,
  onAddObject,
  onDuplicateObject,
  onToggleVisibility,
  onDeleteObject,
  onSelectProject,
  onCreateProject,
  onDuplicateProject,
  onDeleteProject,
  onResetStarters,
}: SceneGraphPanelProps) {
  return (
    <aside
      className="w-64 lg:w-72 shrink-0 h-full border-r flex flex-col overflow-hidden ne-surface"
      aria-label="Scene Graph and Project Library"
    >
      {/* Parametric Primitive Creator */}
      <div className="p-3 border-b" style={{ borderColor: 'var(--ne-rule)' }}>
        <div className="flex items-center justify-between mb-2">
          <span
            className="text-[11px] font-semibold uppercase tracking-wider"
            style={{ color: 'var(--ne-graphite)' }}
          >
            Add Parametric Mesh
          </span>
        </div>
        <div className="grid grid-cols-3 gap-1.5">
          {GEOMETRY_KINDS.map((kind) => (
            <button
              key={kind}
              type="button"
              onClick={() => onAddObject(kind)}
              className="ne-btn-secondary px-2 py-1.5 text-xs flex items-center justify-center gap-1 truncate"
              title={`Add ${GEOMETRY_LABELS[kind]}`}
              data-testid={kind === 'box' ? 'scene3d-add-box-btn' : `scene3d-add-${kind}-btn`}
            >
              <Plus className="w-3 h-3 shrink-0 opacity-70" />
              <span className="truncate">{SHORT_GEOM_LABELS[kind]}</span>
            </button>
          ))}
        </div>
      </div>

      {/* Scene Objects List */}
      <div className="flex-1 min-h-0 flex flex-col overflow-hidden">
        <div
          className="px-3 py-2 border-b flex items-center justify-between"
          style={{ borderColor: 'var(--ne-rule)' }}
        >
          <div className="flex items-center gap-1.5">
            <Layers className="w-3.5 h-3.5" style={{ color: 'var(--ne-accent)' }} />
            <span className="text-xs font-semibold">Scene Graph</span>
          </div>
          <span
            className="px-2 py-0.5 rounded-full text-[11px] font-semibold ne-mono"
            style={{
              backgroundColor: 'var(--ne-accent-soft)',
              color: 'var(--ne-accent)',
            }}
            data-testid="scene3d-object-count"
          >
            {activeProject.objects.length}
          </span>
        </div>

        <ul
          className="flex-1 overflow-y-auto p-2 space-y-1"
          data-testid="scene3d-object-list"
        >
          {activeProject.objects.length === 0 ? (
            <li
              className="p-4 text-center text-xs rounded-lg border border-dashed"
              style={{
                borderColor: 'var(--ne-rule-strong)',
                color: 'var(--ne-graphite)',
              }}
            >
              Empty scene. Add a mesh above or open AI Scene Architect.
            </li>
          ) : (
            activeProject.objects.map((obj: SceneObject) => {
              const selected = obj.id === selectedObjectId;
              return (
                <li
                  key={obj.id}
                  className="group flex items-center gap-1.5 px-2 py-1.5 rounded-lg border transition-colors"
                  style={
                    selected
                      ? {
                          backgroundColor: 'var(--ne-accent-soft)',
                          borderColor: 'var(--ne-accent)',
                        }
                      : {
                          backgroundColor: 'transparent',
                          borderColor: 'transparent',
                        }
                  }
                  data-testid={`scene3d-object-row-${obj.id}`}
                >
                  <button
                    type="button"
                    onClick={() => onSelectObject(obj.id)}
                    className="flex-1 min-w-0 flex items-center gap-2 text-left cursor-pointer"
                  >
                    <span
                      className="w-3 h-3 rounded-sm border border-black/20 shrink-0"
                      style={{
                        backgroundColor: obj.material.color,
                        opacity: obj.visible ? 1 : 0.35,
                      }}
                    />
                    <div className="min-w-0 flex-1">
                      <div
                        className="text-xs font-medium truncate"
                        style={{ opacity: obj.visible ? 1 : 0.5 }}
                      >
                        {obj.name}
                      </div>
                      <div
                        className="text-[10px] truncate"
                        style={{ color: 'var(--ne-graphite)' }}
                      >
                        {GEOMETRY_LABELS[obj.geometry]}
                      </div>
                    </div>
                  </button>

                  <div className="flex items-center gap-0.5 shrink-0">
                    <button
                      type="button"
                      onClick={() => onToggleVisibility(obj.id)}
                      className="p-1 rounded hover:bg-black/5 dark:hover:bg-white/10 cursor-pointer"
                      aria-label={obj.visible ? `Hide ${obj.name}` : `Show ${obj.name}`}
                      title={obj.visible ? 'Hide mesh' : 'Show mesh'}
                    >
                      {obj.visible ? (
                        <Eye className="w-3.5 h-3.5 opacity-70" />
                      ) : (
                        <EyeOff className="w-3.5 h-3.5 opacity-45" />
                      )}
                    </button>
                    <button
                      type="button"
                      onClick={() => onDuplicateObject(obj.id)}
                      className="p-1 rounded hover:bg-black/5 dark:hover:bg-white/10 cursor-pointer"
                      aria-label={`Duplicate ${obj.name}`}
                      title="Duplicate mesh"
                    >
                      <Copy className="w-3.5 h-3.5 opacity-70" />
                    </button>
                    <button
                      type="button"
                      onClick={() => onDeleteObject(obj.id)}
                      className="p-1 rounded hover:bg-black/5 dark:hover:bg-white/10 cursor-pointer"
                      style={{ color: 'var(--ne-danger)' }}
                      aria-label={`Delete ${obj.name}`}
                      title="Delete mesh"
                    >
                      <Trash2 className="w-3.5 h-3.5 opacity-80" />
                    </button>
                  </div>
                </li>
              );
            })
          )}
        </ul>
      </div>

      {/* Local Scene Library */}
      <div
        className="border-t p-3 space-y-2 max-h-52 overflow-y-auto ne-panel"
        style={{ borderColor: 'var(--ne-rule)' }}
      >
        <div className="flex items-center justify-between gap-1">
          <span
            className="text-[11px] font-semibold uppercase tracking-wider"
            style={{ color: 'var(--ne-graphite)' }}
          >
            Local Scenes ({projects.length})
          </span>
          <div className="flex items-center gap-1">
            <button
              type="button"
              onClick={onCreateProject}
              className="p-1 rounded hover:bg-black/5 dark:hover:bg-white/10 cursor-pointer"
              title="New blank scene"
              aria-label="Create new scene"
              data-testid="scene3d-new-scene-btn"
            >
              <FolderPlus className="w-3.5 h-3.5" />
            </button>
            <button
              type="button"
              onClick={onDuplicateProject}
              className="p-1 rounded hover:bg-black/5 dark:hover:bg-white/10 cursor-pointer"
              title="Duplicate active scene"
              aria-label="Duplicate active scene"
            >
              <Copy className="w-3.5 h-3.5" />
            </button>
            <button
              type="button"
              onClick={onResetStarters}
              className="p-1 rounded hover:bg-black/5 dark:hover:bg-white/10 cursor-pointer"
              title="Restore starter showcase scenes"
              aria-label="Restore starter scenes"
            >
              <RotateCcw className="w-3.5 h-3.5" />
            </button>
          </div>
        </div>

        <div className="space-y-1">
          {projects.map((proj) => {
            const active = proj.id === activeProject.id;
            return (
              <div
                key={proj.id}
                className="flex items-center gap-1 rounded-md border px-2 py-1.5"
                style={
                  active
                    ? {
                        backgroundColor: 'var(--ne-surface)',
                        borderColor: 'var(--ne-accent)',
                      }
                    : {
                        backgroundColor: 'transparent',
                        borderColor: 'transparent',
                      }
                }
              >
                <button
                  type="button"
                  onClick={() => onSelectProject(proj.id)}
                  className="flex-1 min-w-0 text-left cursor-pointer"
                  data-testid={`scene3d-project-btn-${proj.id}`}
                >
                  <div className="text-xs font-medium truncate">{proj.name}</div>
                  <div
                    className="text-[10px] ne-mono"
                    style={{ color: 'var(--ne-graphite)' }}
                  >
                    {proj.objects.length} meshes · {proj.lightingPreset}
                  </div>
                </button>
                {projects.length > 1 ? (
                  <button
                    type="button"
                    onClick={() => onDeleteProject(proj.id)}
                    className="p-1 rounded opacity-60 hover:opacity-100 cursor-pointer"
                    style={{ color: 'var(--ne-danger)' }}
                    aria-label={`Delete scene ${proj.name}`}
                    title="Delete scene"
                  >
                    <Trash2 className="w-3 h-3" />
                  </button>
                ) : null}
              </div>
            );
          })}
        </div>
      </div>
    </aside>
  );
}
