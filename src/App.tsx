import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./styles.css";

interface ProjectMeta {
  name: string;
  display_name: string;
  author: string;
  version: string;
  unique_id: string;
}

interface LoadedProject {
  format_version: string;
  project: ProjectMeta;
}

type Status = { kind: "idle" | "success" | "error"; message: string };

function statusOf(kind: Status["kind"], message: string): Status {
  return { kind, message };
}

function App() {
  // New project form
  const [name, setName] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [author, setAuthor] = useState("");
  const [dir, setDir] = useState("");

  // Open / validate
  const [projectPath, setProjectPath] = useState("");

  const [status, setStatus] = useState<Status>(statusOf("idle", ""));
  const [loaded, setLoaded] = useState<LoadedProject | null>(null);
  const [assetWarnings, setAssetWarnings] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);

  async function run(action: () => Promise<unknown>, okPrefix: string, okSuffix = "") {
    setBusy(true);
    setStatus(statusOf("idle", ""));
    try {
      const result = await action();
      const detail = result == null ? "" : `: ${String(result)}`;
      setStatus(statusOf("success", `${okPrefix}${detail}${okSuffix}`));
    } catch (err) {
      setStatus(statusOf("error", String(err)));
    } finally {
      setBusy(false);
    }
  }

  async function createProject() {
    await run(
      () => invoke<string>("create_project", { name, displayName, author, dir }),
      "Projekt erstellt",
    );
  }

  async function openProject() {
    setBusy(true);
    setStatus(statusOf("idle", ""));
    try {
      const project = await invoke<LoadedProject>("load_project", { path: projectPath });
      setLoaded(project);
      try {
        const warnings = await invoke<string[]>("check_project_assets", { path: projectPath });
        setAssetWarnings(warnings);
      } catch {
        setAssetWarnings([]);
      }
      setStatus(statusOf("success", `Projekt geöffnet und valide: ${project.project.display_name}`));
    } catch (err) {
      setLoaded(null);
      setAssetWarnings([]);
      setStatus(statusOf("error", String(err)));
    } finally {
      setBusy(false);
    }
  }

  async function validateProject() {
    await run(
      () => invoke<null>("validate_project", { path: projectPath }),
      "Validierung erfolgreich",
    );
  }

  return (
    <main className="container">
      <h1>Open3DS Maker</h1>
      <p className="subtitle">
        Game builder for Nintendo 3DS homebrew — CIA output, dual-screen and touch support.
      </p>

      <section className="panel">
        <h2>Neues Projekt anlegen</h2>
        <div className="form-grid">
          <label>
            Projektname (kebab-case)
            <input
              value={name}
              onChange={(e) => setName(e.currentTarget.value)}
              placeholder="my-first-game"
            />
          </label>
          <label>
            Anzeigename
            <input
              value={displayName}
              onChange={(e) => setDisplayName(e.currentTarget.value)}
              placeholder="My First 3DS Game"
            />
          </label>
          <label>
            Autor
            <input
              value={author}
              onChange={(e) => setAuthor(e.currentTarget.value)}
              placeholder="Your Name"
            />
          </label>
          <label>
            Zielordner
            <input
              value={dir}
              onChange={(e) => setDir(e.currentTarget.value)}
              placeholder="/path/to/projects"
            />
          </label>
        </div>
        <button onClick={createProject} disabled={busy}>
          Projekt erstellen
        </button>
      </section>

      <section className="panel">
        <h2>Projekt öffnen / validieren</h2>
        <div className="form-grid">
          <label>
            Pfad zur .o3dsproj-Datei
            <input
              value={projectPath}
              onChange={(e) => setProjectPath(e.currentTarget.value)}
              placeholder="/path/to/project.o3dsproj"
            />
          </label>
        </div>
        <div className="row">
          <button onClick={openProject} disabled={busy}>
            Projekt öffnen
          </button>
          <button onClick={validateProject} disabled={busy}>
            Validieren
          </button>
        </div>
        {loaded && (
          <div className="project-info">
            <h3>{loaded.project.display_name}</h3>
            <dl>
              <dt>Author</dt>
              <dd>{loaded.project.author}</dd>
              <dt>Version</dt>
              <dd>{loaded.project.version}</dd>
              <dt>Title ID</dt>
              <dd>{loaded.project.unique_id}</dd>
              <dt>Format</dt>
              <dd>{loaded.format_version}</dd>
            </dl>
            {assetWarnings.length > 0 && (
              <div className="asset-warnings">
                <h4>Fehlende Assets</h4>
                <ul>
                  {assetWarnings.map((w) => (
                    <li key={w}>{w}</li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        )}
      </section>

      {status.kind !== "idle" && (
        <div className={`status ${status.kind}`} role="status">
          {status.message}
        </div>
      )}
    </main>
  );
}

export default App;
