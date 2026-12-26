import json, pathlib, subprocess

def sub(f, old, new):
    p = pathlib.Path(f); s = p.read_text(); assert old in s, (f, old); p.write_text(s.replace(old, new, 1))

a = 'src/App.tsx'
sub(a, 'import Editor from "./Editor";', 'import { open } from "@tauri-apps/plugin-dialog";\nimport Editor from "./Editor";')

# Neues Projekt gleich öffnen
s = pathlib.Path(a).read_text()
i = s.index('  async function createProject() {')
j = s.index('  async function openProject() {')
s = s[:i] + '''  async function createProject() {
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

''' + s[j:]
pathlib.Path(a).write_text(s)

sub(a, 'async function openProject() {', 'async function openProject(path: string = projectPath) {')
sub(a, '"load_project", { path: projectPath }', '"load_project", { path }')
sub(a, 'setLoadedPath(projectPath);', 'setLoadedPath(path);')
sub(a, '"check_project_assets", { path: projectPath }', '"check_project_assets", { path }')
sub(a, 'onClick={openProject}', 'onClick={() => openProject()}')
sub(a, 'onChange={(e) => setName(e.currentTarget.value)}', 'autoCapitalize="off" autoCorrect="off" onChange={(e) => setName(e.currentTarget.value.toLowerCase().replace(/ /g, "-"))}')

def button_after(placeholder, handler, text):
    s = pathlib.Path(a).read_text()
    i = s.index(f'placeholder="{placeholder}"')
    j = s.index('/>', i) + 2
    s = s[:j] + f'\n<button type="button" onClick={{{handler}}}>{text}</button>' + s[j:]
    pathlib.Path(a).write_text(s)

button_after('/path/to/projects', 'pickFolder', 'Ordner wählen …')
button_after('/path/to/project.o3dsproj', 'pickProject', 'Projektdatei wählen …')
button_after('/path/to/sprite.png', 'pickSprite', 'PNG wählen …')

# Meldungen immer sichtbar
css = pathlib.Path('src/styles.css')
css.write_text(css.read_text() + '''
.status[role="status"] {
  position: fixed;
  left: 1rem;
  right: 1rem;
  bottom: 1rem;
  z-index: 20;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.25);
}
''')

# Jedes neue Projekt bekommt einen Boden
pr = 'src-tauri/src/project.rs'
s = pathlib.Path(pr).read_text()
i = s.index('pub fn new(name: &str')
k = s.index('properties: None,', s.index('"player_spawn".to_string()', i))
k = s.index('}', k) + 1
s = s[:k] + ''', SceneObject {
                    id: "platform_1".to_string(),
                    object_type: "platform".to_string(),
                    position: [0.0, 200.0],
                    size: Some([400.0, 40.0]),
                    layer: 0,
                    sprite: None,
                    properties: None,
                }''' + s[k:]
pathlib.Path(pr).write_text(s)

# Datei-Dialog einbinden
sub('src-tauri/src/lib.rs', 'tauri::Builder::default()\n', 'tauri::Builder::default()\n        .plugin(tauri_plugin_dialog::init())\n')
sub('src-tauri/Cargo.toml', '[dependencies]\n', '[dependencies]\ntauri-plugin-dialog = "~2.9"\n')
cap = pathlib.Path('src-tauri/capabilities'); cap.mkdir(exist_ok=True)
(cap / 'default.json').write_text(json.dumps({"identifier": "default", "windows": ["*"], "permissions": ["core:default", "dialog:default"]}, indent=2) + '\n')
subprocess.run(['npm', 'install', '--package-lock-only', '--save-exact', '--no-audit', '--no-fund', '@tauri-apps/plugin-dialog@2.9.0'], check=True)
