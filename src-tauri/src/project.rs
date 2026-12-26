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
    /// Event-driven game rules. Defaults to empty so older project files
    /// (without this field) still load.
    #[serde(default)]
    pub rules: Vec<EventRule>,
    /// User-provided C/C++ source files compiled with the runtime.
    /// Defaults to empty for backward compatibility.
    #[serde(default)]
    pub sources: Vec<SourceFile>,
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

/// A single action within an event rule. `params` holds action-specific
/// key/value arguments (flexible for forward compatibility).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Action {
    pub action: String,
    #[serde(default)]
    pub params: BTreeMap<String, serde_json::Value>,
}

/// A user-provided C or C++ source file that gets compiled together with
/// the runtime. Paths are relative to the project root (e.g. "src/my_code.c").
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SourceFile {
    pub path: String,
    /// "c" or "cpp". Defaults to ".cpp" extension detection on save.
    #[serde(default)]
    pub language: String,
}

/// An event-driven rule: when `event` fires (optionally for `target`),
/// execute the list of `actions`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EventRule {
    pub id: String,
    pub event: String,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub actions: Vec<Action>,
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
                }, SceneObject {
                    id: "platform_1".to_string(),
                    object_type: "platform".to_string(),
                    position: [0.0, 200.0],
                    size: Some([400.0, 40.0]),
                    layer: 0,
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
            rules: Vec::new(),
            sources: Vec::new(),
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

        for rule in &self.rules {
            if rule.id.is_empty() {
                errors.push("rule has an empty id".to_string());
            }
            if rule.event.is_empty() {
                errors.push(format!("rule '{}' has an empty event", rule.id));
            }
            for action in &rule.actions {
                if action.action.is_empty() {
                    errors.push(format!("rule '{}' has an action with empty type", rule.id));
                }
            }
        }

        for src in &self.sources {
            if src.path.is_empty() {
                errors.push("source file has an empty path".to_string());
            } else if src.path.contains("..") || src.path.starts_with('/') {
                errors.push(format!("source path '{}' must be relative and safe", src.path));
            }
            if !src.language.is_empty() && src.language != "c" && src.language != "cpp" {
                errors.push(format!(
                    "source '{}' has invalid language '{}' (expected 'c' or 'cpp')",
                    src.path, src.language
                ));
            }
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

    /// Export the event rules as a JSON array for the runtime.
    pub fn export_rules_json(&self) -> String {
        serde_json::to_string_pretty(&self.rules).unwrap_or_else(|_| "[]".to_string())
    }

    /// Export the event rules in the line-based format the C++ runtime can
    /// parse without a JSON library.
    ///
    ///   rule <id> <event> <target-or-dash>
    ///   action <rule_id> <action_type> <params-json>
    pub fn export_rules_data(&self) -> String {
        let mut out = String::from("# Open3DS Runtime Rules\n");
        for rule in &self.rules {
            let target = if rule.target.is_empty() {
                "-".to_string()
            } else {
                rule.target.clone()
            };
            out.push_str(&format!("rule {} {} {}\n", rule.id, rule.event, target));
            for action in &rule.actions {
                let params =
                    serde_json::to_string(&action.params).unwrap_or_else(|_| "{}".to_string());
                out.push_str(&format!("action {} {} {}\n", rule.id, action.action, params));
            }
        }
        out
    }

    /// Export the project as a simple line-based runtime data file that the C++
    /// runtime can parse without a JSON library.
    ///
    /// Format (one record per line, space-separated, `#` starts a comment):
    ///   format 1
    ///   screen top <content> <w> <h>
    ///   screen bottom <content> <w> <h>
    ///   touch <id> <action> <x> <y> <w> <h>
    ///   scene <id> <name_with_underscores>
    ///   object <id> <type> <x> <y> <layer> <w> <h>
    pub fn export_runtime_data(&self) -> String {
        let mut out = String::from("# Open3DS Runtime Data\nformat 1\n");
        let t = &self.screens.top;
        out.push_str(&format!(
            "screen top {} {} {}\n",
            t.content, t.resolution[0], t.resolution[1]
        ));
        let b = &self.screens.bottom;
        out.push_str(&format!(
            "screen bottom {} {} {}\n",
            b.content, b.resolution[0], b.resolution[1]
        ));
        for r in &b.touch_regions {
            out.push_str(&format!(
                "touch {} {} {} {} {} {}\n",
                r.id, r.action, r.rect[0], r.rect[1], r.rect[2], r.rect[3]
            ));
        }
        for scene in &self.scenes {
            let scene_name = scene.name.replace(' ', "_");
            out.push_str(&format!("scene {} {}\n", scene.id, scene_name));
            for o in &scene.objects {
                let [w, h] = o.size.unwrap_or([24.0, 24.0]);
                out.push_str(&format!(
                    "object {} {} {} {} {} {} {}\n",
                    o.id, o.object_type, o.position[0], o.position[1], o.layer, w, h
                ));
                if let Some(key) = &o.sprite {
                    out.push_str(&format!("sprite {} {}\n", o.id, key));
                }
            }
        }
        out
    }
}

pub const PNG_MAGIC: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

/// Validate an asset key: only safe characters, no path traversal.
fn sanitize_asset_key(key: &str) -> Result<String, String> {
    if key.is_empty()
        || key.contains("..")
        || !key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err(format!("invalid asset key '{key}'"));
    }
    Ok(key.to_string())
}

/// Read PNG dimensions from the IHDR chunk. Returns (width, height).
pub fn png_dimensions(data: &[u8]) -> Result<(u32, u32), String> {
    if data.len() < 24 || data[..8] != PNG_MAGIC {
        return Err("not a PNG file (bad magic bytes)".to_string());
    }
    if &data[12..16] != b"IHDR" {
        return Err("PNG missing IHDR chunk".to_string());
    }
    let w = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
    let h = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
    Ok((w, h))
}

/// Import a PNG sprite into the project: validates the file, copies it into
/// `assets/sprites/`, and registers it in `assets.sprites` under `key`.
/// Returns a human-readable summary. The caller is responsible for saving.
pub fn import_sprite(
    project: &mut ProjectFile,
    project_dir: &Path,
    source: &Path,
    key: &str,
) -> Result<String, String> {
    let key = sanitize_asset_key(key)?;
    let data = fs::read(source)
        .map_err(|e| format!("cannot read '{}': {}", source.display(), e))?;
    let (w, h) = png_dimensions(&data)?;

    let sprites_dir = project_dir.join("assets/sprites");
    fs::create_dir_all(&sprites_dir)
        .map_err(|e| format!("cannot create '{}': {}", sprites_dir.display(), e))?;
    let file_name = format!("{key}.png");
    let target = sprites_dir.join(&file_name);
    fs::write(&target, &data)
        .map_err(|e| format!("cannot write '{}': {}", target.display(), e))?;

    let rel = format!("assets/sprites/{file_name}");
    project.assets.sprites.insert(key.clone(), rel.clone());
    Ok(format!("'{key}' imported ({w}x{h}) -> {rel}"))
}

/// Titel-ID mit Unique ID im Homebrew-Bereich 0xF0000-0xF7FFF.
pub fn generate_title_id() -> String {
    let micros = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_micros())
        .unwrap_or(0);
    format!("00040000{:06X}00", 0xF0000 | (micros & 0x7FFF) as u32)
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
        assert!(id.starts_with("000400000F"));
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

    fn fake_png(width: u32, height: u32) -> Vec<u8> {
        let mut data = PNG_MAGIC.to_vec();
        data.extend_from_slice(&13u32.to_be_bytes()); // IHDR length
        data.extend_from_slice(b"IHDR");
        data.extend_from_slice(&width.to_be_bytes());
        data.extend_from_slice(&height.to_be_bytes());
        data.extend_from_slice(&[8, 6, 0, 0, 0]); // bit depth, color type, etc.
        data
    }

    #[test]
    fn sources_roundtrip_and_validation() {
        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        assert!(p.sources.is_empty());
        p.sources.push(SourceFile {
            path: "src/my_code.c".to_string(),
            language: "c".to_string(),
        });
        assert!(p.validate().is_ok());

        let json = serde_json::to_string(&p).unwrap();
        let loaded: ProjectFile = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.sources.len(), 1);
        assert_eq!(loaded.sources[0].path, "src/my_code.c");

        // Unsafe path is rejected
        let mut bad = ProjectFile::new("my-game", "My Game", "Tester");
        bad.sources.push(SourceFile {
            path: "../evil.c".to_string(),
            language: "c".to_string(),
        });
        assert!(bad.validate().is_err());
    }

    #[test]
    fn new_project_has_empty_rules_and_is_valid() {
        let p = ProjectFile::new("my-game", "My Game", "Tester");
        assert!(p.rules.is_empty());
        assert!(p.validate().is_ok());
    }

    #[test]
    fn rules_roundtrip_and_export() {
        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        let mut params = BTreeMap::new();
        params.insert("sound".to_string(), serde_json::json!("coin"));
        p.rules.push(EventRule {
            id: "rule_collect".to_string(),
            event: "collect_item".to_string(),
            target: "coin_1".to_string(),
            actions: vec![Action {
                action: "play_sound".to_string(),
                params,
            }],
        });
        assert!(p.validate().is_ok());

        let json = serde_json::to_string(&p).unwrap();
        let loaded: ProjectFile = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.rules.len(), 1);
        assert_eq!(loaded.rules[0].event, "collect_item");
        assert_eq!(loaded.rules[0].actions[0].action, "play_sound");

        let exported = p.export_rules_json();
        assert!(exported.contains("rule_collect"));
        assert!(exported.contains("play_sound"));
    }

    #[test]
    fn export_rules_data_line_based() {
        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        let mut params = BTreeMap::new();
        params.insert("sound".to_string(), serde_json::json!("coin"));
        p.rules.push(EventRule {
            id: "r1".to_string(),
            event: "collect_item".to_string(),
            target: "coin_1".to_string(),
            actions: vec![Action {
                action: "play_sound".to_string(),
                params,
            }],
        });
        let data = p.export_rules_data();
        assert!(data.contains("rule r1 collect_item coin_1"), "data: {data}");
        assert!(data.contains("action r1 play_sound"), "data: {data}");
    }

    #[test]
    fn invalid_rule_is_rejected() {
        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        p.rules.push(EventRule {
            id: "bad".to_string(),
            event: String::new(),
            target: String::new(),
            actions: vec![],
        });
        assert!(p.validate().is_err());
    }

    #[test]
    fn export_runtime_data_contains_expected_records() {
        let p = ProjectFile::new("my-game", "My Game", "Tester");
        let data = p.export_runtime_data();
        assert!(data.contains("format 1"));
        assert!(data.contains("screen top game_world 400 240"));
        assert!(data.contains("screen bottom status_menu 320 240"));
        assert!(data.contains("touch btn_pause pause 10 10 80 40"));
        assert!(data.contains("scene level_1 Level_1"));
        assert!(data.contains("object player_start player_spawn 50 180 1 24 24"));
    }

    #[test]
    fn png_dimensions_reads_ihdr() {
        let data = fake_png(32, 48);
        assert_eq!(png_dimensions(&data).unwrap(), (32, 48));
    }

    #[test]
    fn png_dimensions_rejects_non_png() {
        assert!(png_dimensions(b"hello world, not a png").is_err());
    }

    #[test]
    fn import_sprite_copies_and_registers() {
        let dir = std::env::temp_dir().join(format!("o3ds-test-import-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let source = dir.join("source.png");
        fs::write(&source, fake_png(32, 32)).unwrap();

        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        let msg = import_sprite(&mut p, &dir, &source, "player").unwrap();
        assert!(msg.contains("32x32"), "unexpected message: {msg}");
        assert_eq!(p.assets.sprites.get("player").unwrap(), "assets/sprites/player.png");
        assert!(dir.join("assets/sprites/player.png").exists());

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn import_sprite_rejects_non_png() {
        let dir = std::env::temp_dir().join(format!("o3ds-test-import-bad-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let source = dir.join("not.png");
        fs::write(&source, b"this is not a png").unwrap();

        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        assert!(import_sprite(&mut p, &dir, &source, "player").is_err());

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn import_sprite_rejects_path_traversal_key() {
        let dir = std::env::temp_dir();
        let source = dir.join("fake.png");
        fs::write(&source, fake_png(8, 8)).unwrap();
        let mut p = ProjectFile::new("my-game", "My Game", "Tester");
        assert!(import_sprite(&mut p, &dir, &source, "../evil").is_err());
        fs::remove_file(&source).ok();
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
