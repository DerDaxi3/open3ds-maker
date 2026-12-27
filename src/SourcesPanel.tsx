import { useState } from "react";
import type { SourceFile } from "./types";

interface Props {
  sources: SourceFile[];
  onChange: (sources: SourceFile[]) => void;
}

export default function SourcesPanel({ sources, onChange }: Props) {
  const [path, setPath] = useState("");
  const [language, setLanguage] = useState("c");
  const [error, setError] = useState("");

  function addSource() {
    const p = path.trim();
    if (!p) return;
    if (p.includes("..") || p.startsWith("/")) {
      setError("Pfad muss relativ und sicher sein (kein '..' und kein absoluter Pfad)");
      return;
    }
    onChange([...sources, { path: p, language }]);
    setPath("");
    setError("");
  }

  function removeSource(index: number) {
    onChange(sources.filter((_, i) => i !== index));
  }

  return (
    <div className="sources-panel">
      <h3>C/C++-Dateien</h3>
      <p className="hint">
        Eigene C/C++-Dateien, die beim Build mit der Runtime kompiliert werden. Pfade relativ zum
        Projektordner.
      </p>
      <ul className="source-list">
        {sources.map((s, i) => (
          <li key={i}>
            <span>
              {s.path} <span className="obj-type">({s.language || "c/cpp"})</span>
            </span>
            <button className="delete" onClick={() => removeSource(i)} title="Entfernen">
              ×
            </button>
          </li>
        ))}
        {sources.length === 0 && <li className="hint">Noch keine C/C++-Dateien hinzugefügt.</li>}
      </ul>
      <div className="form-grid">
        <label>
          Pfad (relativ zum Projekt)
          <input
            value={path}
            onChange={(e) => setPath(e.currentTarget.value)}
            placeholder="src/my_code.c"
          />
        </label>
        <label>
          Sprache
          <select value={language} onChange={(e) => setLanguage(e.currentTarget.value)}>
            <option value="c">C</option>
            <option value="cpp">C++</option>
          </select>
        </label>
      </div>
      {error && <p className="status error">{error}</p>}
      <button onClick={addSource} disabled={!path.trim()}>
        + Datei hinzufügen
      </button>
    </div>
  );
}
