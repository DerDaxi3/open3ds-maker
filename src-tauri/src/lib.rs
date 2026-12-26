pub mod project;

use project::ProjectFile;
use std::path::Path;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            greet,
            create_project,
            load_project,
            save_project,
            validate_project,
            check_project_assets,
            import_sprite,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You're using Open3DS Maker.", name)
}

/// Create a new project in the given directory and save it as
/// `<name>.o3dsproj`. Returns the path of the created file.
#[tauri::command]
fn create_project(name: String, display_name: String, author: String, dir: String) -> Result<String, String> {
    let project = ProjectFile::new(&name, &display_name, &author);
    let path = Path::new(&dir).join(format!("{}.o3dsproj", project.project.name));
    project.save_atomic(&path)?;
    Ok(path.to_string_lossy().to_string())
}

/// Load and validate a project file. Returns the parsed project on success.
#[tauri::command]
fn load_project(path: String) -> Result<ProjectFile, String> {
    ProjectFile::load(Path::new(&path))
}

/// Validate and atomically save a project file.
#[tauri::command]
fn save_project(path: String, project: ProjectFile) -> Result<(), String> {
    project.save_atomic(Path::new(&path))
}

/// Check whether a project file exists, parses, and passes validation.
#[tauri::command]
fn validate_project(path: String) -> Result<(), String> {
    ProjectFile::load(Path::new(&path)).map(|_| ())
}

/// Check that all asset files referenced by a project exist on disk.
/// Returns a list of human-readable warnings (empty = all assets present).
#[tauri::command]
fn check_project_assets(path: String) -> Result<Vec<String>, String> {
    let project = ProjectFile::load(Path::new(&path))?;
    let dir = Path::new(&path)
        .parent()
        .ok_or_else(|| "project path has no parent directory".to_string())?;
    Ok(project.check_assets(dir))
}

/// Import a PNG sprite into a project: validates the PNG, copies it into the
/// project's assets/sprites folder, registers it, and saves the project.
/// Returns the updated project.
#[tauri::command]
fn import_sprite(project_path: String, source_path: String, key: String) -> Result<ProjectFile, String> {
    let path = Path::new(&project_path);
    let dir = path
        .parent()
        .ok_or_else(|| "project path has no parent directory".to_string())?;
    let mut project = ProjectFile::load(path)?;
    project::import_sprite(&mut project, dir, Path::new(&source_path), &key)?;
    project.save_atomic(path)?;
    Ok(project)
}
