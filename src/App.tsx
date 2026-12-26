import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import Editor from "./Editor";
import "./styles.css";
import type { ProjectFile, ToolchainInfo, BuildValidation, BuildReport } from "./types";

type Status = { kind: "idle" | "success" | "error"; message: string };
const idle: Status = { kind: "idle", message: "" };

function App() {
  // New project form
  const [name, setName] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [author, setAuthor] = useState("");
  const [dir, setDir] = useState("");

  // Open / validate
  const [projectPath, setProjectPath] = useState("");

  const [status, setStatus] = useState<Status>(idle);
  const [project, setProject] = useState<ProjectFile | null>(null);
  const [loadedPath, setLoadedPath] = useState("");
  const [assetWarnings, setAssetWarnings] = useState<string[]>([]);
  const [tab, setTab] = useState<"projects" | "editor">("projects");
  const [busy, setBusy] = useState(false);
  const [importSource, setImportSource] = useState("");
  const [importKey, setImportKey] = useState("");
  const [toolchain, setToolchain] = useState<ToolchainInfo | null>(null);
  const [buildValidation, setBuildValidation] = useState<BuildValidation | null>(null);
  const runtimeDir = "bundled";
  const [buildFormat, setBuildFormat] = useState<"cia" | "3dsx" | "both">("cia");
  const [buildReport, setBuildReport] = useState<BuildReport | null>(null);

  async function run(action: () => Promise<unknown>, okPrefix: string) {
    setBusy(true);
    setStatus(idle);
    try {
      const result = await action();
      const detail = result == null ? "" : `: ${String(result)}`;
      setStatus({ kind: "success", message: `${okPrefix}${detail}` });
    } catch (err) {
      setStatus({ kind: "error", message: String(err) });
    } finally {
      setBusy(false);
    }
  }

  async function createProject() {
    let created = "";
    await run(async () => {
      created = await invoke<string>("create_project", { name, displayName, author, dir });
      return created;
    }, "Projekt erstellt");
    if (created) {
      setProjectPath(created);
      await openProject(created);
    }
  }

  async function pickFolder() {
    const picked = await open({ directory: true });
    if (typeof picked === "string") setDir(picked);
  }

  async function pickProject() {
    const picked = await open({ filters: [{ name: "Open3DS-Projekt", extensions: ["o3dsproj"] }] });
    if (typeof picked === "string") {
      setProjectPath(picked);
      await openProject(picked);
    }
  }

  async function pickSprite() {
    const picked = await open({ filters: [{ name: "PNG-Bild", extensions: ["png"] }] });
    if (typeof picked === "string") setImportSource(picked);
  }

  async function openProject(path: string = projectPath) {
    setBusy(true);
    setStatus(idle);
    try {
      const p = await invoke<ProjectFile>("load_project", { path });
      setProject(p);
      setLoadedPath(path);
      try {
        const warnings = await invoke<string[]>("check_project_assets", { path });
        setAssetWarnings(warnings);
      } catch {
        setAssetWarnings([]);
      }
      setStatus({ kind: "success", message: `Projekt geöffnet: ${p.project.display_name}` });
    } catch (err) {
      setProject(null);
      setAssetWarnings([]);
      setStatus({ kind: "error", message: String(err) });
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

  async function checkToolchain() {
    setBusy(true);
    try {
      const info = await invoke<ToolchainInfo>("detect_toolchain");
      setToolchain(info);
    } catch (err) {
      setStatus({ kind: "error", message: String(err) });
    } finally {
      setBusy(false);
    }
  }

  async function validateBuild() {
    if (!loadedPath) return;
    setBusy(true);
    try {
      const result = await invoke<BuildValidation>("validate_build", { projectPath: loadedPath });
      setBuildValidation(result);
    } catch (err) {
      setStatus({ kind: "error", message: String(err) });
    } finally {
      setBusy(false);
    }
  }

  async function build() {
    if (!loadedPath || !runtimeDir) return;
    setBusy(true);
    setBuildReport(null);
    setStatus(idle);
    try {
      const report = await invoke<BuildReport>("build_project", {
        projectPath: loadedPath,
        runtimeDir,
        format: buildFormat,
      });
      setBuildReport(report);
      setStatus(
        report.success
          ? { kind: "success", message: `Build erfolgreich: ${report.outputs.join(", ")}` }
          : { kind: "error", message: "Build fehlgeschlagen — siehe Protokoll" },
      );
    } catch (err) {
      setStatus({ kind: "error", message: String(err) });
    } finally {
      setBusy(false);
    }
  }

  async function importSprite() {
    setBusy(true);
    setStatus(idle);
    try {
      const updated = await invoke<ProjectFile>("import_sprite", {
        projectPath: loadedPath,
        sourcePath: importSource,
        key: importKey,
      });
      setProject(updated);
      setStatus({ kind: "success", message: `Sprite '${importKey}' importiert` });
      setImportSource("");
      setImportKey("");
    } catch (err) {
      setStatus({ kind: "error", message: String(err) });
    } finally {
      setBusy(false);
    }
  }

  return (
    <main className="container wide">
      <h1>Open3DS Maker</h1>
      <p className="subtitle">
        Game builder for Nintendo 3DS homebrew — CIA output, dual-screen and touch support.
      </p>

      <div className="tabs">
        <button className={tab === "projects" ? "tab active" : "tab"} onClick={() => setTab("projects")}>
          Projekte
        </button>
        <button
          className={tab === "editor" ? "tab active" : "tab"}
          onClick={() => setTab("editor")}
          disabled={!project}
          title={project ? "Editor öffnen" : "Zuerst ein Projekt öffnen"}
        >
          Editor
        </button>
      </div>

      {tab === "projects" && (
        <>
          <section className="panel">
            <h2>Neues Projekt anlegen</h2>
            <div className="form-grid">
              <label>
                Projektname (kebab-case)
                <input value={name} autoCapitalize="off" autoCorrect="off" onChange={(e) => setName(e.currentTarget.value.toLowerCase().replace(/ /g, "-"))} placeholder="my-first-game" />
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
                <input value={author} onChange={(e) => setAuthor(e.currentTarget.value)} placeholder="Your Name" />
              </label>
              <label>
                Zielordner
                <input value={dir} onChange={(e) => setDir(e.currentTarget.value)} placeholder="/path/to/projects" />
<button type="button" onClick={pickFolder}>Ordner wählen …</button>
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
<button type="button" onClick={pickProject}>Projektdatei wählen …</button>
              </label>
            </div>
            <div className="row">
              <button onClick={() => openProject()} disabled={busy}>
                Projekt öffnen
              </button>
              <button onClick={validateProject} disabled={busy}>
                Validieren
              </button>
            </div>
            {project && (
              <div className="project-info">
                <h3>{project.project.display_name}</h3>
                <dl>
                  <dt>Autor</dt>
                  <dd>{project.project.author}</dd>
                  <dt>Version</dt>
                  <dd>{project.project.version}</dd>
                  <dt>Title ID</dt>
                  <dd>{project.project.unique_id}</dd>
                  <dt>Format</dt>
                  <dd>{project.format_version}</dd>
                  <dt>Szenen</dt>
                  <dd>{project.scenes.length}</dd>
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
                <button className="primary" onClick={() => setTab("editor")}>
                  Editor öffnen
                </button>
              </div>
            )}
          </section>

          {project && (
            <section className="panel">
              <h2>Sprite importieren (PNG)</h2>
              <div className="form-grid">
                <label>
                  Quell-PNG-Datei
                  <input
                    value={importSource}
                    onChange={(e) => setImportSource(e.currentTarget.value)}
                    placeholder="/path/to/sprite.png"
                  />
<button type="button" onClick={pickSprite}>PNG wählen …</button>
                </label>
                <label>
                  Sprite-Key
                  <input
                    value={importKey}
                    onChange={(e) => setImportKey(e.currentTarget.value)}
                    placeholder="player"
                  />
                </label>
              </div>
              <button onClick={importSprite} disabled={busy || !importSource || !importKey}>
                Importieren
              </button>
              {Object.keys(project.assets.sprites).length > 0 && (
                <p className="hint">
                  Importierte Sprites: {Object.keys(project.assets.sprites).join(", ")}
                </p>
              )}
            </section>
          )}

          <section className="panel">
            <h2>Build & Toolchain</h2>
            <div className="row">
              <button onClick={checkToolchain} disabled={busy}>
                Toolchain erkennen
              </button>
              {project && (
                <button onClick={validateBuild} disabled={busy}>
                  Build validieren
                </button>
              )}
            </div>

            {toolchain && (
              <div className="toolchain-info">
                <p>
                  devkitPro: {toolchain.devkitpro ?? "nicht gefunden"}{" "}
                  {toolchain.devkitarm && `· devkitARM: ${toolchain.devkitarm}`}
                </p>
                {toolchain.tools.length > 0 && (
                  <p className="hint">
                    Gefunden: {toolchain.tools.map(([name]) => name).join(", ")}
                  </p>
                )}
                {toolchain.missing.length > 0 && (
                  <p className="toolchain-missing">
                    Fehlend: {toolchain.missing.join(", ")} — bitte devkitPro installieren
                    (dkp-pacman -S 3ds-dev) und makerom bereitstellen.
                  </p>
                )}
                {toolchain.missing.length === 0 && toolchain.devkitpro && (
                  <p className="status success">Toolchain vollständig.</p>
                )}
              </div>
            )}

            {buildValidation && (
              <div className="build-validation">
                {buildValidation.errors.length === 0 ? (
                  <p className="status success">
                    Projekt ist build-bereit{buildValidation.warnings.length > 0 ? ` (${buildValidation.warnings.length} Warnung(en))` : ""}.
                  </p>
                ) : (
                  <div className="status error">
                    <strong>Build blockiert:</strong>
                    <ul>
                      {buildValidation.errors.map((e) => (
                        <li key={e}>{e}</li>
                      ))}
                    </ul>
                  </div>
                )}
                {buildValidation.warnings.length > 0 && (
                  <div className="asset-warnings">
                    <h4>Warnungen</h4>
                    <ul>
                      {buildValidation.warnings.map((w) => (
                        <li key={w}>{w}</li>
                      ))}
                    </ul>
                  </div>
                )}
              </div>
            )}

            {project && (
              <div className="build-controls">
                <h3>Bauen</h3>
                <div className="form-grid">
                  <label>
                    Ausgabeformat
                    <select
                      value={buildFormat}
                      onChange={(e) => setBuildFormat(e.currentTarget.value as typeof buildFormat)}
                    >
                      <option value="cia">CIA (Standard)</option>
                      <option value="3dsx">3DSX</option>
                      <option value="both">CIA + 3DSX</option>
                    </select>
                  </label>
                </div>
                <button className="primary" onClick={build} disabled={busy || !runtimeDir}>
                  {buildFormat === "cia" ? "CIA bauen" : buildFormat === "3dsx" ? "3DSX bauen" : "CIA + 3DSX bauen"}
                </button>
                <p className="hint">
                  Der Build paketiert lokal. Es wird nichts auf einem 3DS installiert.
                </p>
              </div>
            )}

            {buildReport && (
              <div className="build-report">
                <h3>Build-Protokoll</h3>
                <ul className="build-steps">
                  {buildReport.steps.map((step, i) => (
                    <li key={i} className={step.success ? "step-ok" : "step-fail"}>
                      {step.success ? "✓" : "✗"} {step.name}
                      {step.command && <code className="step-cmd">{step.command}</code>}
                    </li>
                  ))}
                </ul>
                {buildReport.outputs.length > 0 && (
                  <p className="status success">
                    Dateien: {buildReport.outputs.join(", ")}
                  </p>
                )}
                <details>
                  <summary> Vollständiges Log</summary>
                  <pre className="build-log">
                    {buildReport.steps
                      .map((s) => {
                        let text = `[${s.success ? "OK" : "FAIL"}] ${s.name}\n`;
                        if (s.command) text += `  $ ${s.command}\n`;
                        if (s.output) text += `  ${s.output}\n`;
                        return text;
                      })
                      .join("")}
                  </pre>
                </details>
              </div>
            )}
          </section>

          {status.kind !== "idle" && (
            <div className={`status ${status.kind}`} role="status">
              {status.message}
            </div>
          )}
        </>
      )}

      {tab === "editor" && project && (
        <Editor key={loadedPath} project={project} path={loadedPath} onSaved={setProject} />
      )}
    </main>
  );
}

export default App;
