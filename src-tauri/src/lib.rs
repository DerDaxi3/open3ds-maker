pub mod builder;
pub mod pipeline;
pub mod project;
pub mod texture;

use project::ProjectFile;
use std::path::Path;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            use tauri::Manager;
            std::env::set_var("O3M_TOOLCHAIN", app.path().resource_dir()?.join("toolchain"));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            create_project,
            load_project,
            save_project,
            validate_project,
            check_project_assets,
            import_sprite,
            export_runtime_data,
            detect_toolchain,
            validate_build,
            build_project,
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
    // Standard-Icon und -Banner mitgeben, damit sofort gebaut werden kann.
    if let Some(tools) = std::env::var_os("O3M_TOOLCHAIN") {
        let assets = Path::new(&dir).join("assets");
        std::fs::create_dir_all(&assets).map_err(|e| e.to_string())?;
        for file in ["icon.png", "banner.png"] {
            let to = assets.join(file);
            if !to.exists() {
                std::fs::copy(Path::new(&tools).join(file), to).map_err(|e| e.to_string())?;
            }
        }
    }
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

/// Export the project's runtime data to `<project_dir>/runtime-data/project.o3dsdata`.
/// Returns the path of the written file.
#[tauri::command]
fn export_runtime_data(project_path: String) -> Result<String, String> {
    let path = Path::new(&project_path);
    let dir = path
        .parent()
        .ok_or_else(|| "project path has no parent directory".to_string())?;
    let project = ProjectFile::load(path)?;
    let out_dir = dir.join("runtime-data");
    std::fs::create_dir_all(&out_dir)
        .map_err(|e| format!("cannot create '{}': {}", out_dir.display(), e))?;
    let out_path = out_dir.join("project.o3dsdata");
    std::fs::write(&out_path, project.export_runtime_data())
        .map_err(|e| format!("cannot write '{}': {}", out_path.display(), e))?;
    if !project.rules.is_empty() {
        let rules_path = out_dir.join("rules.o3dsdata");
        std::fs::write(&rules_path, project.export_rules_data())
            .map_err(|e| format!("cannot write '{}': {}", rules_path.display(), e))?;
    }
    Ok(out_path.to_string_lossy().to_string())
}

/// Detect the devkitPro toolchain and required build tools.
#[tauri::command]
fn detect_toolchain() -> builder::ToolchainInfo {
    builder::detect_toolchain()
}

/// Validate whether a project is ready to be built (CIA metadata, screens,
/// touch config, required asset files). Returns errors and warnings.
#[tauri::command]
fn validate_build(project_path: String) -> Result<builder::BuildValidation, String> {
    let path = Path::new(&project_path);
    let dir = path
        .parent()
        .ok_or_else(|| "project path has no parent directory".to_string())?;
    let project = ProjectFile::load(path)?;
    Ok(builder::validate_build(&project, dir))
}

/// Build a project into CIA and/or 3DSX. `format` is "cia", "3dsx", or
/// "both". `runtime_dir` is the folder containing the 3DS runtime sources
/// (with a Makefile). Returns a build report with every step. Does not
/// install anything on a device.
#[tauri::command]
fn build_project(project_path: String, runtime_dir: String, format: String) -> pipeline::BuildReport {
    pipeline::build_project(Path::new(&project_path), Path::new(&runtime_dir), &format)
}
