import { useState } from "react";
import type { BottomScreenConfig, TouchRegion } from "./types";

interface Props {
  bottom: BottomScreenConfig;
  onChange: (regions: TouchRegion[]) => void;
}

const emptyForm = { id: "", action: "pause", x: 10, y: 10, w: 80, h: 40 };
const TOUCH_ACTIONS = ["pause", "toggle_menu", "restart"];

export default function TouchRegionsPanel({ bottom, onChange }: Props) {
  const [form, setForm] = useState(emptyForm);
  const [editingId, setEditingId] = useState<string | null>(null);

  const regions = bottom.touch_regions;

  function startAdd() {
    setEditingId(null);
    setForm(emptyForm);
  }

  function startEdit(region: TouchRegion) {
    setEditingId(region.id);
    const [x, y, w, h] = region.rect;
    setForm({ id: region.id, action: region.action, x, y, w, h });
  }

  function submit() {
    if (!form.id.trim() || !form.action.trim()) return;
    const region: TouchRegion = {
      id: form.id.trim(),
      action: form.action.trim(),
      rect: [form.x, form.y, form.w, form.h],
    };
    if (editingId) {
      onChange(regions.map((r) => (r.id === editingId ? region : r)));
    } else {
      if (regions.some((r) => r.id === region.id)) return; // duplicate id
      onChange([...regions, region]);
    }
    startAdd();
  }

  function remove(id: string) {
    onChange(regions.filter((r) => r.id !== id));
    if (editingId === id) startAdd();
  }

  const set = (patch: Partial<typeof form>) => setForm((f) => ({ ...f, ...patch }));

  return (
    <div className="touch-panel">
      <h3>Touch-Bereiche (Bottom Screen)</h3>
      <ul className="touch-list">
        {regions.map((r) => (
          <li key={r.id} className={r.id === editingId ? "selected" : ""}>
            <button className="list-item" onClick={() => startEdit(r)}>
              {r.id} <span className="obj-type">→ {r.action}</span>
            </button>
            <button className="delete" onClick={() => remove(r.id)} title="Löschen">
              ×
            </button>
          </li>
        ))}
        {regions.length === 0 && <li className="hint">Keine Touch-Bereiche definiert.</li>}
      </ul>

      <div className="touch-form">
        <div className="form-grid">
          <label>
            ID
            <input value={form.id} onChange={(e) => set({ id: e.currentTarget.value })} placeholder="btn_pause" />
          </label>
          <label>
            Aktion
            <select value={form.action} onChange={(e) => set({ action: e.currentTarget.value })}>
              {TOUCH_ACTIONS.map((action) => (
                <option key={action} value={action}>
                  {action}
                </option>
              ))}
              {form.action && !TOUCH_ACTIONS.includes(form.action) && (
                <option value={form.action}>{form.action}</option>
              )}
            </select>
          </label>
          <label>
            X
            <input type="number" value={form.x} onChange={(e) => set({ x: Number(e.currentTarget.value) })} />
          </label>
          <label>
            Y
            <input type="number" value={form.y} onChange={(e) => set({ y: Number(e.currentTarget.value) })} />
          </label>
          <label>
            Breite
            <input type="number" value={form.w} onChange={(e) => set({ w: Number(e.currentTarget.value) })} />
          </label>
          <label>
            Höhe
            <input type="number" value={form.h} onChange={(e) => set({ h: Number(e.currentTarget.value) })} />
          </label>
        </div>
        <div className="row">
          <button onClick={submit} disabled={!form.id.trim() || !form.action.trim()}>
            {editingId ? "Änderung übernehmen" : "Touch-Bereich hinzufügen"}
          </button>
          {editingId && (
            <button onClick={startAdd}>Abbrechen</button>
          )}
        </div>
      </div>
    </div>
  );
}
