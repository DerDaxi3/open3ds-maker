//! Build pipeline support: devkitPro toolchain detection and build validation.
//!
//! This module is intentionally free of Tauri dependencies so it can be
//! unit-tested in isolation with plain `cargo test`.

use serde::Serialize;
use std::path::{Path, PathBuf};

use crate::project::ProjectFile;

/// Tools the CIA/3DSX build pipeline needs. `makerom` may live outside
/// devkitPro (Project_CTR); detection also checks PATH.
const REQUIRED_TOOLS: &[&str] = &["3dsxtool", "makerom", "bannertool", "mkromfs3ds", "smdhtool"];

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ToolchainInfo {
    pub devkitpro: Option<String>,
    pub devkitarm: Option<String>,
    /// (tool name, full path) for tools that were found.
    pub tools: Vec<(String, String)>,
    /// Names of tools that were not found.
    pub missing: Vec<String>,
}

impl ToolchainInfo {
    pub fn is_complete(&self) -> bool {
        self.devkitpro.is_some() && self.devkitarm.is_some() && self.missing.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct BuildValidation {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

impl BuildValidation {
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }
}

fn find_in_dirs(tool: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    for dir in dirs {
        for name in [tool.to_string(), format!("{tool}.exe")] {
            let candidate = dir.join(&name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    // Last resort: look on PATH.
    if let Ok(path_var) = std::env::var("PATH") {
        let path_dirs: Vec<PathBuf> = std::env::split_paths(&path_var).collect();
        for name in [tool.to_string(), format!("{tool}.exe")] {
            let candidate = find_in_dirs_no_path(&name, &path_dirs);
            if candidate.is_some() {
                return candidate;
            }
        }
    }
    None
}

fn find_in_dirs_no_path(name: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    for dir in dirs {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Detect the devkitPro toolchain: DEVKITPRO/DEVKITARM environment variables
/// (with /opt/devkitpro fallback) and the required build tools.
pub fn detect_toolchain() -> ToolchainInfo {
    let devkitpro = std::env::var_os("DEVKITPRO")
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .or_else(|| {
            let p = PathBuf::from("/opt/devkitpro");
            p.is_dir().then_some(p)
        });

    let devkitarm = std::env::var_os("DEVKITARM")
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .or_else(|| devkitpro.as_ref().and_then(|d| {
            let p = d.join("devkitARM");
            p.is_dir().then_some(p)
        }));

    let mut search_dirs: Vec<PathBuf> = Vec::new();
    if let Some(ref d) = devkitpro {
        search_dirs.push(d.join("tools/bin"));
    }
    if let Some(ref d) = devkitarm {
        search_dirs.push(d.join("bin"));
    }

    let mut tools = Vec::new();
    let mut missing = Vec::new();
    for tool in REQUIRED_TOOLS {
        match find_in_dirs(tool, &search_dirs) {
            Some(path) => tools.push((tool.to_string(), path.to_string_lossy().to_string())),
            None => missing.push(tool.to_string()),
        }
    }

    ToolchainInfo {
        devkitpro: devkitpro.map(|p| p.to_string_lossy().to_string()),
        devkitarm: devkitarm.map(|p| p.to_string_lossy().to_string()),
        tools,
        missing,
    }
}

/// Validate that a project is ready to be built into CIA/3DSX.
/// Errors block the build; warnings do not.
pub fn validate_build(project: &ProjectFile, project_dir: &Path) -> BuildValidation {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    // CIA metadata completeness.
    if project.cia_metadata.icon.is_empty() {
        errors.push("CIA metadata: no icon configured".to_string());
    }
    if project.cia_metadata.banner.is_empty() {
        errors.push("CIA metadata: no banner configured".to_string());
    }
    let title_id = project
        .cia_metadata
        .title_id
        .as_deref()
        .unwrap_or(&project.project.unique_id);
    if title_id.len() != 16 || !title_id.chars().all(|c| c.is_ascii_hexdigit()) {
        errors.push(format!(
            "title ID '{title_id}' is invalid (need exactly 16 hex characters)"
        ));
    }

    // Both screens must have content assigned; touch regions must be sane.
    if project.screens.top.content.is_empty() {
        errors.push("top screen has no content assigned".to_string());
    }
    if project.screens.bottom.content.is_empty() {
        errors.push("bottom screen has no content assigned".to_string());
    }
    for region in &project.screens.bottom.touch_regions {
        if region.rect[2] <= 0 || region.rect[3] <= 0 {
            errors.push(format!(
                "touch region '{}' has non-positive width/height",
                region.id
            ));
        }
    }

    if project.build.outputs.is_empty() {
        errors.push("no build outputs selected (need cia and/or 3dsx)".to_string());
    }

    // Files required for packaging must exist on disk.
    let require_file = |rel: &str, label: &str, errors: &mut Vec<String>| {
        if rel.is_empty() {
            return;
        }
        if !project_dir.join(rel).is_file() {
            errors.push(format!("{label} '{rel}' is missing (required for build)"));
        }
    };
    require_file(&project.cia_metadata.icon, "icon", &mut errors);
    require_file(&project.cia_metadata.banner, "banner", &mut errors);
    if let Some(audio) = &project.cia_metadata.banner_audio {
        require_file(audio, "banner audio", &mut errors);
    }

    BuildValidation { errors, warnings }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("o3ds-builder-{tag}-{}", std::process::id()));
        fs::create_dir_all(dir.join("assets")).unwrap();
        dir
    }

    fn project_with_assets(dir: &Path) -> ProjectFile {
        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        fs::write(dir.join("assets/icon.png"), b"png").unwrap();
        fs::write(dir.join("assets/banner.png"), b"png").unwrap();
        p
    }

    #[test]
    fn detect_toolchain_does_not_panic_and_accounts_for_all_tools() {
        let info = detect_toolchain();
        assert_eq!(
            info.tools.len() + info.missing.len(),
            REQUIRED_TOOLS.len(),
            "every required tool must be either found or reported missing"
        );
    }

    #[test]
    fn validate_build_accepts_complete_project() {
        let dir = temp_dir("ok");
        let p = project_with_assets(&dir);
        let result = validate_build(&p, &dir);
        assert!(result.is_ok(), "unexpected errors: {:?}", result.errors);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn validate_build_rejects_missing_icon_file() {
        let dir = temp_dir("noicon");
        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        // banner exists but icon does not
        fs::write(dir.join("assets/banner.png"), b"png").unwrap();
        p.cia_metadata.icon = "assets/icon.png".to_string();
        let result = validate_build(&p, &dir);
        assert!(!result.is_ok());
        assert!(result.errors.iter().any(|e| e.contains("icon")));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn validate_build_rejects_invalid_title_id() {
        let dir = temp_dir("badid");
        let mut p = project_with_assets(&dir);
        p.project.unique_id = "xyz".to_string();
        p.cia_metadata.title_id = None;
        let result = validate_build(&p, &dir);
        assert!(!result.is_ok());
        assert!(result.errors.iter().any(|e| e.contains("title ID")));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn validate_build_rejects_unassigned_screens() {
        let dir = temp_dir("noscreens");
        let mut p = project_with_assets(&dir);
        p.screens.top.content = String::new();
        let result = validate_build(&p, &dir);
        assert!(!result.is_ok());
        assert!(result.errors.iter().any(|e| e.contains("top screen")));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn validate_build_rejects_bad_touch_region() {
        let dir = temp_dir("badtouch");
        let mut p = project_with_assets(&dir);
        p.screens.bottom.touch_regions[0].rect = [10, 10, 0, 40];
        let result = validate_build(&p, &dir);
        assert!(!result.is_ok());
        assert!(result.errors.iter().any(|e| e.contains("touch region")));
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn validate_build_rejects_empty_outputs() {
        let dir = temp_dir("nooutputs");
        let mut p = project_with_assets(&dir);
        p.build.outputs.clear();
        let result = validate_build(&p, &dir);
        assert!(!result.is_ok());
        assert!(result.errors.iter().any(|e| e.contains("outputs")));
        fs::remove_dir_all(&dir).ok();
    }
}
