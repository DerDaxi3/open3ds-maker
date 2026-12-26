//! Project model, validation, and atomic persistence for .o3dsproj files.
//!
//! This module is intentionally free of any Tauri dependencies so it can be
//! unit-tested in isolation with plain `cargo test`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub const FORMAT_VERSION: &str = "1.0";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectFile {
    pub format_version: String,
    pub project: ProjectMeta,
    pub cia_metadata: CiaMetadata,
    pub screens: Screens,
    pub scenes: Vec<Scene>,
    pub assets: Assets,
    pub input: InputConfig,
    pub build: BuildConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProjectMeta {
    pub name: String,
    pub display_name: String,
    pub author: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    pub unique_id: String,
    #[serde(default = "default_product_code")]
    pub product_code: String,
}

fn default_product_code() -> String {
    "OTM0".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CiaMetadata {
    pub icon: String,
    pub banner: String,
    #[serde(default)]
    pub banner_audio: Option<String>,
    #[serde(default)]
    pub title_id: Option<String>,
    #[serde(default)]
    pub logo: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Screens {
    pub top: ScreenConfig,
    pub bottom: BottomScreenConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScreenConfig {
    pub resolution: [u32; 2],
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BottomScreenConfig {
    pub resolution: [u32; 2],
    pub content: String,
    pub touch_enabled: bool,
    pub touch_regions: Vec<TouchRegion>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TouchRegion {
    pub id: String,
    /// [x, y, width, height] in bottom-screen pixels.
    pub rect: [i32; 4],
    pub action: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Scene {
    pub id: String,
    pub name: String,
    pub objects: Vec<SceneObject>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SceneObject {
    pub id: String,
    #[serde(rename = "type")]
    pub object_type: String,
    pub position: [f64; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<[f64; 2]>,
    pub layer: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub properties: Option<BTreeMap<String, serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Assets {
    #[serde(default)]
    pub sprites: BTreeMap<String, String>,
    #[serde(default)]
    pub tilesets: BTreeMap<String, String>,
    #[serde(default)]
    pub audio: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InputConfig {
    #[serde(rename = "move")]
    pub move_control: String,
    pub jump: String,
    #[serde(default)]
    pub interact: Option<String>,
    #[serde(default)]
    pub pause: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BuildConfig {
    pub outputs: Vec<String>,
    pub output_dir: String,
    pub default_output: String,
}

/// Error type collecting all validation problems so the UI can show them at once.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidationErrors(pub Vec<String>);

impl std::fmt::Display for ValidationErrors {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0.join("; "))
    }
}

impl std::error::Error for ValidationErrors {}

fn is_hex_id(s: &str) -> bool {
    s.len() == 16 && s.chars().all(|c| c.is_ascii_hexdigit())
}

fn is_kebab_case(s: &str) -> bool {
    !s.is_empty()
        && s.chars().next().is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && s
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn is_semver(s: &str) -> bool {
    let parts: Vec<&str> = s.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

impl ProjectFile {
    /// Create a new project with sensible defaults for a minimal dual-screen
    /// platformer scene. Generates a unique title ID.
    pub fn new(name: &str, display_name: &str, author: &str) -> Self {
        let unique_id = generate_title_id();
        ProjectFile {
            format_version: FORMAT_VERSION.to_string(),
            project: ProjectMeta {
                name: name.to_string(),
                display_name: display_name.to_string(),
                author: author.to_string(),
                version: "1.0.0".to_string(),
                description: String::new(),
                unique_id: unique_id.clone(),
                product_code: default_product_code(),
            },
            cia_metadata: CiaMetadata {
                icon: "assets/icon.png".to_string(),
                banner: "assets/banner.png".to_string(),
                banner_audio: None,
                title_id: Some(unique_id),
                logo: None,
            },
            screens: Screens {
                top: ScreenConfig {
                    resolution: [400, 240],
                    content: "game_world".to_string(),
                },
                bottom: BottomScreenConfig {
                    resolution: [320, 240],
                    content: "status_menu".to_string(),
                    touch_enabled: true,
                    touch_regions: vec![TouchRegion {
                        id: "btn_pause".to_string(),
                        rect: [10, 10, 80, 40],
                        action: "pause".to_string(),
                    }],
                },
            },
            scenes: vec![Scene {
                id: "level_1".to_string(),
                name: "Level 1".to_string(),
                objects: vec![SceneObject {
                    id: "player_start".to_string(),
                    object_type: "player_spawn".to_string(),
                    position: [50.0, 180.0],
                    size: None,
                    layer: 1,
                    sprite: None,
                    properties: None,
                }],
            }],
            assets: Assets {
                sprites: BTreeMap::new(),
                tilesets: BTreeMap::new(),
                audio: BTreeMap::new(),
            },
            input: InputConfig {
                move_control: "circle_pad".to_string(),
                jump: "button_b".to_string(),
                interact: Some("button_a".to_string()),
                pause: Some("button_start".to_string()),
            },
            build: BuildConfig {
                outputs: vec!["cia".to_string(), "3dsx".to_string()],
                output_dir: "build/".to_string(),
                default_output: "cia".to_string(),
            },
        }
    }

    /// Validate the project against the format rules. Returns all problems found.
    pub fn validate(&self) -> Result<(), ValidationErrors> {
        let mut errors = Vec::new();

        if self.format_version != FORMAT_VERSION {
            errors.push(format!(
                "unsupported format_version '{}' (expected '{}')",
                self.format_version, FORMAT_VERSION
            ));
        }
        if !is_kebab_case(&self.project.name) {
            errors.push(format!(
                "project.name '{}' must be lowercase kebab-case",
                self.project.name
            ));
        }
        if !is_semver(&self.project.version) {
            errors.push(format!(
                "project.version '{}' must be semver x.y.z",
                self.project.version
            ));
        }
        if !is_hex_id(&self.project.unique_id) {
            errors.push(format!(
                "project.unique_id '{}' must be 16 hex characters",
                self.project.unique_id
            ));
        }
        if let Some(tid) = &self.cia_metadata.title_id {
            if !is_hex_id(tid) {
                errors.push(format!(
                    "cia_metadata.title_id '{}' must be 16 hex characters",
                    tid
                ));
            }
        }
        if self.scenes.is_empty() {
            errors.push("scenes must contain at least one scene".to_string());
        }
        for scene in &self.scenes {
            for obj in &scene.objects {
                if obj.object_type.is_empty() {
                    errors.push(format!(
                        "scene '{}' object '{}' has empty type",
                        scene.id, obj.id
                    ));
                }
            }
        }
        if self.build.outputs.is_empty() {
            errors.push("build.outputs must not be empty".to_string());
        }
        for output in &self.build.outputs {
            if output != "cia" && output != "3dsx" {
                errors.push(format!("build.outputs contains unknown format '{}'", output));
            }
        }
        if self.build.default_output != "cia" && self.build.default_output != "3dsx" {
            errors.push(format!(
                "build.default_output '{}' must be 'cia' or '3dsx'",
                self.build.default_output
            ));
        }
        if !self.build.outputs.contains(&self.build.default_output) {
            errors.push(
                "build.default_output must be one of build.outputs".to_string(),
            );
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(ValidationErrors(errors))
        }
    }

    /// Load a project file from disk and validate it.
    pub fn load(path: &Path) -> Result<Self, String> {
        let content = fs::read_to_string(path)
            .map_err(|e| format!("cannot read '{}': {}", path.display(), e))?;
        let project: ProjectFile = serde_json::from_str(&content)
            .map_err(|e| format!("cannot parse '{}': {}", path.display(), e))?;
        project
            .validate()
            .map_err(|e| format!("validation failed: {}", e))?;
        Ok(project)
    }

    /// Check that referenced asset files exist relative to the project
    /// directory. Returns human-readable warnings for missing files.
    /// Assets are warnings (not hard errors) because a project may be
    /// moved to another machine before assets are copied over.
    pub fn check_assets(&self, project_dir: &Path) -> Vec<String> {
        let mut warnings = Vec::new();
        let mut check = |rel: &str, label: String| {
            if rel.is_empty() {
                return;
            }
            let p = project_dir.join(rel);
            if !p.exists() {
                warnings.push(format!(
                    "{label} '{rel}' not found (expected at {})",
                    p.display()
                ));
            }
        };
        check(&self.cia_metadata.icon, "icon".to_string());
        check(&self.cia_metadata.banner, "banner".to_string());
        if let Some(audio) = &self.cia_metadata.banner_audio {
            check(audio, "banner audio".to_string());
        }
        for (name, rel) in &self.assets.sprites {
            check(rel, format!("sprite '{name}'"));
        }
        for (name, rel) in &self.assets.tilesets {
            check(rel, format!("tileset '{name}'"));
        }
        for (name, rel) in &self.assets.audio {
            check(rel, format!("audio '{name}'"));
        }
        warnings
    }

    /// Serialize and save atomically: write to a temp file in the same
    /// directory, then rename over the target. A crash mid-write never
    /// leaves a truncated project file.
    pub fn save_atomic(&self, path: &Path) -> Result<(), String> {
        self.validate()
            .map_err(|e| format!("refusing to save invalid project: {}", e))?;
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("cannot serialize project: {}", e))?;
        let tmp = path.with_extension("o3dsproj.tmp");
        fs::write(&tmp, json)
            .map_err(|e| format!("cannot write temp file '{}': {}", tmp.display(), e))?;
        fs::rename(&tmp, path)
            .map_err(|e| format!("cannot rename temp file to '{}': {}", path.display(), e))?;
        Ok(())
    }
}

/// Generate a unique 16-hex-char title ID based on the current time.
/// Homebrew title IDs conventionally start with 0004000000.
pub fn generate_title_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let unique = (nanos & 0xFFFFFFFFFFFF) as u64;
    format!("0004000000{:06X}", unique % 0x1000000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_project_is_valid() {
        let p = ProjectFile::new("my-game", "My Game", "Tester");
        assert!(p.validate().is_ok(), "new project should validate: {:?}", p.validate());
    }

    #[test]
    fn generated_title_id_has_valid_format() {
        let id = generate_title_id();
        assert!(is_hex_id(&id), "generated id '{}' must be 16 hex chars", id);
        assert!(id.starts_with("0004000000"));
    }

    #[test]
    fn invalid_title_id_is_rejected() {
        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        p.project.unique_id = "not-valid".to_string();
        assert!(p.validate().is_err());
    }

    #[test]
    fn invalid_project_name_is_rejected() {
        let p = ProjectFile::new("My Game!", "My Game", "Tester");
        assert!(p.validate().is_err());
    }

    #[test]
    fn invalid_version_is_rejected() {
        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        p.project.version = "1.0".to_string();
        assert!(p.validate().is_err());
    }

    #[test]
    fn empty_scenes_are_rejected() {
        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        p.scenes.clear();
        assert!(p.validate().is_err());
    }

    #[test]
    fn unknown_build_output_is_rejected() {
        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        p.build.outputs.push("exe".to_string());
        assert!(p.validate().is_err());
    }

    #[test]
    fn default_output_must_be_in_outputs() {
        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        p.build.outputs = vec!["3dsx".to_string()];
        p.build.default_output = "cia".to_string();
        assert!(p.validate().is_err());
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join(format!("o3ds-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.o3dsproj");

        let p = ProjectFile::new("my-game", "My Game", "Tester");
        p.save_atomic(&path).unwrap();
        let loaded = ProjectFile::load(&path).unwrap();
        assert_eq!(p, loaded);

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn load_rejects_invalid_json() {
        let dir = std::env::temp_dir().join(format!("o3ds-test-bad-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("bad.o3dsproj");
        fs::write(&path, "{ not json").unwrap();
        assert!(ProjectFile::load(&path).is_err());
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn input_move_key_roundtrip() {
        // Regression test: the project format uses the key "move" (see
        // project-format/schema.json), not "move_control".
        let p = ProjectFile::new("my-game", "My Game", "Tester");
        let json = serde_json::to_string(&p).unwrap();
        assert!(json.contains("\"move\":"), "serialized input must use 'move' key: {json}");
        assert!(!json.contains("move_control"), "must not serialize 'move_control'");
        let loaded: ProjectFile = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.input.move_control, "circle_pad");
    }

    #[test]
    fn check_assets_reports_missing_files() {
        let dir = std::env::temp_dir().join(format!("o3ds-test-assets-{}", std::process::id()));
        fs::create_dir_all(dir.join("assets")).unwrap();
        // Only the icon exists; banner and sprites are missing.
        fs::write(dir.join("assets/icon.png"), b"png").unwrap();

        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        p.assets.sprites.insert(
            "player".to_string(),
            "assets/sprites/player.png".to_string(),
        );

        let warnings = p.check_assets(&dir);
        assert_eq!(warnings.len(), 2, "expected banner + sprite warnings: {warnings:?}");
        assert!(warnings.iter().any(|w| w.contains("banner")));
        assert!(warnings.iter().any(|w| w.contains("player")));
        assert!(!warnings.iter().any(|w| w.contains("icon")));

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn check_assets_no_warnings_when_all_exist() {
        let dir = std::env::temp_dir().join(format!("o3ds-test-assets-ok-{}", std::process::id()));
        fs::create_dir_all(dir.join("assets")).unwrap();
        fs::write(dir.join("assets/icon.png"), b"png").unwrap();
        fs::write(dir.join("assets/banner.png"), b"png").unwrap();

        let p = ProjectFile::new("my-game", "My Game", "Tester");
        let warnings = p.check_assets(&dir);
        assert!(warnings.is_empty(), "expected no warnings: {warnings:?}");

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn save_refuses_invalid_project() {
        let dir = std::env::temp_dir().join(format!("o3ds-test-invalid-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("invalid.o3dsproj");

        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        p.project.unique_id = "bad".to_string();
        assert!(p.save_atomic(&path).is_err());
        assert!(!path.exists(), "invalid project must not be written");

        fs::remove_dir_all(&dir).ok();
    }
}
