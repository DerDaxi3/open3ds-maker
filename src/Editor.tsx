import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import ScreenPreview from "./ScreenPreview";
import TouchRegionsPanel from "./TouchRegionsPanel";
import RulesPanel from "./RulesPanel";
import SourcesPanel from "./SourcesPanel";
import { OBJECT_TYPES } from "./types";
import type { ProjectFile, Scene, SceneObject } from "./types";

interface History {
  past: ProjectFile[];
  present: ProjectFile;
  future: ProjectFile[];
}

export default function Editor({
  project,
  path,
  onSaved,
}: {
  project: ProjectFile;
  path: string;
  onSaved: (p: ProjectFile) => void;
}) {
  const [history, setHistory] = useState<History>({ past: [], present: project, future: [] });
  const [sceneIndex, setSceneIndex] = useState(0);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [newType, setNewType] = useState<string>("platform");
  const [status, setStatus] = useState<{ kind: "success" | "error" | ""; msg: string }>({ kind: "", msg: "" });

  const present = history.present;
  const scene: Scene | undefined = present.scenes[sceneIndex];
  const selected = scene?.objects.find((o) => o.id === selectedId) ?? null;

  function commit(next: ProjectFile) {
    setHistory((h) => ({ past: [...h.past, h.present], present: next, future: [] }));
    setStatus({ kind: "", msg: "" });
  }

  function undo() {
    setHistory((h) => {
      if (h.past.length === 0) return h;
      const prev = h.past[h.past.length - 1];
      return { past: h.past.slice(0, -1), present: prev, future: [h.present, ...h.future] };
    });
  }

  function redo() {
    setHistory((h) => {
      if (h.future.length === 0) return h;
      const next = h.future[0];
      return { past: [...h.past, h.present], present: next, future: h.future.slice(1) };
    });
  }

  function updateScene(mut: (s: Scene) => Scene) {
    const scenes = present.scenes.map((s, i) => (i === sceneIndex ? mut(s) : s));
    commit({ ...present, scenes });
  }

  function addObject() {
    const obj: SceneObject = {
      id: `${newType}_${Date.now().toString(36)}`,
      type: newType,
      position: [50, 50],
      layer: 1,
      ...(newType === "platform" || newType === "obstacle" || newType === "collision_area"
        ? { size: [100, 20] as [number, number] }
        : newType === "enemy_spawn"
          ? { size: [32, 32] as [number, number] }
          : {}),
    };
    updateScene((s) => ({ ...s, objects: [...s.objects, obj] }));
    setSelectedId(obj.id);
  }

  function removeObject(id: string) {
    updateScene((s) => ({ ...s, objects: s.objects.filter((o) => o.id !== id) }));
    if (selectedId === id) setSelectedId(null);
  }

  function updateSelected(patch: Partial<SceneObject>) {
    if (!selectedId) return;
    updateScene((s) => ({
      ...s,
      objects: s.objects.map((o) => (o.id === selectedId ? { ...o, ...patch } : o)),
    }));
  }

  function moveObject(id: string, x: number, y: number) {
    updateScene((s) => ({
      ...s,
      objects: s.objects.map((o) => (o.id === id ? { ...o, position: [x, y] as [number, number] } : o)),
    }));
  }

  function addScene() {
    const n = present.scenes.length + 1;
    const newScene: Scene = { id: `level_${n}`, name: `Level ${n}`, objects: [] };
    commit({ ...present, scenes: [...present.scenes, newScene] });
    setSceneIndex(present.scenes.length);
  }

  async function save() {
    try {
      await invoke("save_project", { path, project: present });
      onSaved(present);
      setStatus({ kind: "success", msg: "Projekt gespeichert und valide" });
    } catch (e) {
      setStatus({ kind: "error", msg: String(e) });
    }
  }

  async function exportData() {
    // Save first so the export reflects the current state on disk.
    try {
      await invoke("save_project", { path, project: present });
      onSaved(present);
      const out = await invoke<string>("export_runtime_data", { projectPath: path });
      setStatus({ kind: "success", msg: `Runtime-Daten exportiert: ${out}` });
    } catch (e) {
      setStatus({ kind: "error", msg: String(e) });
    }
  }

  return (
    <div className="editor">
      <div className="editor-toolbar">
        <label>
          Szene
          <select value={sceneIndex} onChange={(e) => setSceneIndex(Number(e.currentTarget.value))}>
            {present.scenes.map((s, i) => (
              <option key={s.id} value={i}>
                {s.name}
              </option>
            ))}
          </select>
        </label>
        <button onClick={addScene}>+ Szene</button>
        <span className="toolbar-sep" />
        <select value={newType} onChange={(e) => setNewType(e.currentTarget.value)}>
          {OBJECT_TYPES.map((t) => (
            <option key={t} value={t}>
              {t}
            </option>
          ))}
        </select>
        <button onClick={addObject}>+ Objekt</button>
        <span className="toolbar-sep" />
        <button onClick={undo} disabled={history.past.length === 0}>
          ↶ Undo
        </button>
        <button onClick={redo} disabled={history.future.length === 0}>
          ↷ Redo
        </button>
        <span className="toolbar-sep" />
        <button className="primary" onClick={save}>
          Speichern
        </button>
        <button onClick={exportData}>Export Runtime-Daten</button>
      </div>

      <ScreenPreview
        screens={present.screens}
        scene={scene}
        selectedId={selectedId}
        onSelect={setSelectedId}
        onObjectMove={moveObject}
      />

      <TouchRegionsPanel
        bottom={present.screens.bottom}
        onChange={(regions) =>
          commit({
            ...present,
            screens: {
              ...present.screens,
              bottom: { ...present.screens.bottom, touch_regions: regions },
            },
          })
        }
      />

      <RulesPanel
        rules={present.rules}
        onChange={(rules) => commit({ ...present, rules })}
      />

      <SourcesPanel
        sources={present.sources}
        onChange={(sources) => commit({ ...present, sources })}
      />

      <div className="editor-bottom">
        <div className="object-list">
          <h3>Objekte ({scene?.objects.length ?? 0})</h3>
          <ul>
            {scene?.objects.map((o) => (
              <li key={o.id}>
                <button
                  className={o.id === selectedId ? "list-item selected" : "list-item"}
                  onClick={() => setSelectedId(o.id)}
                >
                  {o.id} <span className="obj-type">{o.type}</span>
                </button>
                <button className="delete" onClick={() => removeObject(o.id)} title="Löschen">
                  ×
                </button>
              </li>
            ))}
          </ul>
        </div>

        <div className="properties">
          <h3>Eigenschaften</h3>
          {selected ? (
            <div className="form-grid">
              <label>
                ID
                <input value={selected.id} disabled />
              </label>
              <label>
                Typ
                <input value={selected.type} disabled />
              </label>
              <label>
                X
                <input
                  type="number"
                  value={selected.position[0]}
                  onChange={(e) =>
                    updateSelected({ position: [Number(e.currentTarget.value), selected.position[1]] })
                  }
                />
              </label>
              <label>
                Y
                <input
                  type="number"
                  value={selected.position[1]}
                  onChange={(e) =>
                    updateSelected({ position: [selected.position[0], Number(e.currentTarget.value)] })
                  }
                />
              </label>
              <label>
                Layer
                <input
                  type="number"
                  value={selected.layer}
                  onChange={(e) => updateSelected({ layer: Number(e.currentTarget.value) })}
                />
              </label>
              <label>
                Breite
                <input
                  type="number"
                  value={selected.size?.[0] ?? 24}
                  onChange={(e) =>
                    updateSelected({
                      size: [Number(e.currentTarget.value), selected.size?.[1] ?? 24],
                    })
                  }
                />
              </label>
              <label>
                Höhe
                <input
                  type="number"
                  value={selected.size?.[1] ?? 24}
                  onChange={(e) =>
                    updateSelected({
                      size: [selected.size?.[0] ?? 24, Number(e.currentTarget.value)],
                    })
                  }
                />
              </label>
            </div>
          ) : (
            <p className="hint">Objekt in der Liste oder im Top-Screen auswählen.</p>
          )}
        </div>
      </div>

      {status.kind !== "" && (
        <div className={`status ${status.kind}`} role="status">
          {status.msg}
        </div>
      )}
    </div>
  );
}
