import { useState } from "react";
import type { Action, EventRule } from "./types";

const EVENTS = [
  "level_start",
  "every_frame",
  "button_pressed",
  "touch",
  "collision_enemy",
  "collect_item",
  "reach_area",
  "timer",
];

const ACTIONS = [
  "set_position",
  "set_velocity",
  "play_animation",
  "set_variable",
  "increase_variable",
  "decrease_variable",
  "play_sound",
  "change_scene",
  "show_text",
  "spawn_object",
  "remove_object",
  "pause_game",
];

interface Props {
  rules: EventRule[];
  onChange: (rules: EventRule[]) => void;
}

export default function RulesPanel({ rules, onChange }: Props) {
  const [newEvent, setNewEvent] = useState(EVENTS[0]);
  const [newTarget, setNewTarget] = useState("");
  const [newAction, setNewAction] = useState(ACTIONS[0]);
  const [paramsJson, setParamsJson] = useState("");
  const [selectedRule, setSelectedRule] = useState<string | null>(null);
  const [error, setError] = useState("");

  const rule = rules.find((r) => r.id === selectedRule) ?? null;

  function addRule() {
    const r: EventRule = {
      id: `rule_${Date.now().toString(36)}`,
      event: newEvent,
      target: newTarget.trim(),
      actions: [],
    };
    onChange([...rules, r]);
    setSelectedRule(r.id);
    setNewTarget("");
  }

  function removeRule(id: string) {
    onChange(rules.filter((r) => r.id !== id));
    if (selectedRule === id) setSelectedRule(null);
  }

  function addAction() {
    if (!rule) return;
    let params: Record<string, unknown> = {};
    if (paramsJson.trim()) {
      try {
        params = JSON.parse(paramsJson);
      } catch {
        setError("Parameter ist kein gültiges JSON (z. B. {\"sound\":\"coin\"})");
        return;
      }
    }
    const action: Action = { action: newAction, params };
    onChange(
      rules.map((r) => (r.id === rule.id ? { ...r, actions: [...r.actions, action] } : r)),
    );
    setParamsJson("");
    setError("");
  }

  function removeAction(ruleId: string, index: number) {
    onChange(
      rules.map((r) =>
        r.id === ruleId ? { ...r, actions: r.actions.filter((_, i) => i !== index) } : r,
      ),
    );
  }

  return (
    <div className="rules-panel">
      <h3>Spielregeln (Events & Aktionen)</h3>

      <div className="rule-list">
        {rules.map((r) => (
          <div key={r.id} className={r.id === selectedRule ? "rule selected" : "rule"}>
            <button className="list-item" onClick={() => setSelectedRule(r.id)}>
              {r.event}
              {r.target && <span className="obj-type"> @ {r.target}</span>}
              <span className="obj-type"> ({r.actions.length} Aktionen)</span>
            </button>
            <button className="delete" onClick={() => removeRule(r.id)} title="Regel löschen">
              ×
            </button>
          </div>
        ))}
        {rules.length === 0 && <p className="hint">Keine Regeln definiert.</p>}
      </div>

      <div className="rule-form">
        <div className="form-grid">
          <label>
            Event
            <select value={newEvent} onChange={(e) => setNewEvent(e.currentTarget.value)}>
              {EVENTS.map((e) => (
                <option key={e} value={e}>
                  {e}
                </option>
              ))}
            </select>
          </label>
          <label>
            Ziel-Objekt (optional)
            <input
              value={newTarget}
              onChange={(e) => setNewTarget(e.currentTarget.value)}
              placeholder="coin_1"
            />
          </label>
        </div>
        <button onClick={addRule}>+ Regel hinzufügen</button>
      </div>

      {rule && (
        <div className="rule-detail">
          <h4>
            {rule.event}
            {rule.target && ` @ ${rule.target}`}
          </h4>
          <ul className="action-list">
            {rule.actions.map((a, i) => (
              <li key={i}>
                <span>
                  {a.action}
                  {Object.keys(a.params).length > 0 && (
                    <code className="action-params">{JSON.stringify(a.params)}</code>
                  )}
                </span>
                <button className="delete" onClick={() => removeAction(rule.id, i)}>
                  ×
                </button>
              </li>
            ))}
            {rule.actions.length === 0 && <li className="hint">Keine Aktionen.</li>}
          </ul>
          <div className="form-grid">
            <label>
              Aktion
              <select value={newAction} onChange={(e) => setNewAction(e.currentTarget.value)}>
                {ACTIONS.map((a) => (
                  <option key={a} value={a}>
                    {a}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Parameter (JSON, optional)
              <input
                value={paramsJson}
                onChange={(e) => setParamsJson(e.currentTarget.value)}
                placeholder='{"sound":"coin"}'
              />
            </label>
          </div>
          {error && <p className="status error">{error}</p>}
          <button onClick={addAction}>+ Aktion hinzufügen</button>
        </div>
      )}
    </div>
  );
}
