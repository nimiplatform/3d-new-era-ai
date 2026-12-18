import { Check, Download, FileJson, Upload, X } from 'lucide-react';
import { useState } from 'react';
import {
  parseSceneBackupJson,
  serializeSceneProject,
  slugifyFilename,
  triggerBrowserDownload,
} from '../scene3d/exporters';
import type { SceneProject } from '../scene3d/types';

interface JsonBackupModalProps {
  readonly open: boolean;
  readonly project: SceneProject;
  readonly onClose: () => void;
  readonly onImportProject: (project: SceneProject) => void;
}

export function JsonBackupModal({
  open,
  project,
  onClose,
  onImportProject,
}: JsonBackupModalProps) {
  const [importText, setImportText] = useState('');
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  if (!open) return null;

  const handleDownloadBackup = () => {
    const json = serializeSceneProject(project);
    triggerBrowserDownload(
      json,
      `${slugifyFilename(project.name)}.scene.json`,
      'application/json;charset=utf-8',
    );
    setNotice(`Downloaded ${slugifyFilename(project.name)}.scene.json`);
    setError(null);
  };

  const handleImportText = () => {
    const parsed = parseSceneBackupJson(importText);
    if (!parsed) {
      setError('Invalid 3D New Era AI JSON scene backup. Expected an "objects" array.');
      setNotice(null);
      return;
    }
    onImportProject(parsed);
    setImportText('');
    setError(null);
    setNotice(`Imported "${parsed.name}" (${parsed.objects.length} meshes).`);
  };

  const handleFileChange = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    const text = await file.text();
    setImportText(text);
    setError(null);
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/45 p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="json-backup-title"
      data-testid="scene3d-json-modal"
    >
      <div
        className="w-full max-w-lg rounded-xl border shadow-2xl overflow-hidden ne-surface"
        style={{ borderColor: 'var(--ne-rule)' }}
      >
        <div
          className="px-4 py-3 border-b flex items-center justify-between"
          style={{ borderColor: 'var(--ne-rule)' }}
        >
          <div className="flex items-center gap-2">
            <FileJson className="w-4 h-4" style={{ color: 'var(--ne-accent)' }} />
            <h2 id="json-backup-title" className="text-sm font-semibold">
              JSON Scene Backup &amp; Import
            </h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            className="p-1 rounded hover:opacity-75 cursor-pointer"
            aria-label="Close JSON backup dialog"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="p-4 space-y-4">
          <div
            className="p-3 rounded-lg border flex items-center justify-between gap-3 ne-panel"
            style={{ borderColor: 'var(--ne-rule)' }}
          >
            <div className="min-w-0">
              <div className="text-xs font-semibold truncate">{project.name}</div>
              <div className="text-[11px]" style={{ color: 'var(--ne-graphite)' }}>
                {project.objects.length} parametric meshes · portable JSON schema v1
              </div>
            </div>
            <button
              type="button"
              onClick={handleDownloadBackup}
              className="ne-btn-primary px-3 py-1.5 inline-flex items-center gap-1.5 shrink-0"
              data-testid="scene3d-json-download-btn"
            >
              <Download className="w-3.5 h-3.5" />
              <span>Export JSON</span>
            </button>
          </div>

          <div className="space-y-2">
            <div className="flex items-center justify-between gap-2">
              <label htmlFor="scene3d-json-input" className="text-xs font-semibold">
                Import Scene JSON
              </label>
              <label
                className="text-xs font-medium hover:underline cursor-pointer inline-flex items-center gap-1"
                style={{ color: 'var(--ne-accent)' }}
              >
                <Upload className="w-3 h-3" />
                <span>Load .json file</span>
                <input
                  type="file"
                  accept=".json,application/json"
                  onChange={handleFileChange}
                  className="hidden"
                />
              </label>
            </div>
            <textarea
              id="scene3d-json-input"
              rows={6}
              value={importText}
              onChange={(e) => setImportText(e.target.value)}
              placeholder='Paste a 3D New Era AI .scene.json backup here...'
              className="ne-input w-full ne-mono text-xs resize-y"
              data-testid="scene3d-json-import-textarea"
            />
          </div>

          {error ? (
            <div
              className="p-2.5 rounded-lg border text-xs"
              style={{
                backgroundColor: 'var(--ne-danger-bg)',
                borderColor: 'var(--ne-danger)',
                color: 'var(--ne-danger)',
              }}
            >
              {error}
            </div>
          ) : null}

          {notice ? (
            <div
              className="p-2.5 rounded-lg border text-xs flex items-center gap-1.5"
              style={{
                backgroundColor: 'var(--ne-ok-bg)',
                borderColor: 'var(--ne-ok)',
                color: 'var(--ne-ok)',
              }}
            >
              <Check className="w-3.5 h-3.5 shrink-0" />
              <span>{notice}</span>
            </div>
          ) : null}

          <div className="flex justify-end gap-2">
            <button
              type="button"
              onClick={onClose}
              className="ne-btn-secondary px-3 py-1.5"
            >
              Close
            </button>
            <button
              type="button"
              onClick={handleImportText}
              disabled={!importText.trim()}
              className="ne-btn-primary px-4 py-1.5"
              data-testid="scene3d-json-import-btn"
            >
              Import into Library
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
