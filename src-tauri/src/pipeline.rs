//! Baut Spiele aus der vorkompilierten Runtime: Die Projektdaten kommen ins
//! RomFS, danach wird nur paketiert. Nutzer brauchen dafür kein devkitPro.

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::builder::{self, ToolchainInfo};
use crate::project::ProjectFile;

#[derive(Debug, Clone, Serialize)]
pub struct BuildStep {
    pub name: String,
    pub command: Option<String>,
    pub success: bool,
    pub output: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BuildReport {
    pub project: String,
    pub title_id: String,
    pub format: String,
    pub toolchain: ToolchainInfo,
    pub steps: Vec<BuildStep>,
    pub success: bool,
    pub outputs: Vec<String>,
    pub timestamp: u64,
    pub checksums: Vec<(String, String)>,
}

impl BuildReport {
    pub fn log(&self) -> String {
        self.steps
            .iter()
            .map(|s| {
                let state = if s.success { "OK" } else { "FEHLER" };
                format!("[{state}] {}\n{}\n", s.name, s.output)
            })
            .collect()
    }
}

fn text(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn io<T>(what: &Path, r: std::io::Result<T>) -> Result<T, String> {
    r.map_err(|e| format!("Dateifehler bei '{}': {e}", what.display()))
}

/// Unique ID aus der Titel-ID, nur im Homebrew-Bereich erlaubt.
fn unique_id(title_id: &str) -> Result<u64, String> {
    let id = u64::from_str_radix(title_id, 16).map_err(|_| "Titel-ID ist keine Hex-Zahl".to_string())?;
    let uid = (id >> 8) & 0xFF_FFFF;
    if (0xF0000..=0xF7FFF).contains(&uid) {
        Ok(uid)
    } else {
        Err(format!(
            "Titel-ID {title_id} liegt außerhalb des Homebrew-Bereichs und könnte ein echtes Spiel überschreiben. Trage z. B. 000400000F3D5000 ein."
        ))
    }
}

/// Eine halbe Sekunde Stille, weil bannertool immer eine Tondatei verlangt.
fn silent_wav() -> Vec<u8> {
    let data = 22_050u32;
    let mut w = b"RIFF".to_vec();
    w.extend((36 + data).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend([1, 0, 1, 0]); // PCM, mono
    w.extend(22_050u32.to_le_bytes());
    w.extend(44_100u32.to_le_bytes());
    w.extend([2, 0, 16, 0]);
    w.extend(b"data");
    w.extend(data.to_le_bytes());
    w.resize(44 + data as usize, 0);
    w
}

fn run(steps: &mut Vec<BuildStep>, name: &str, tools: &Path, tool: &str, args: &[String]) -> Result<(), String> {
    let file = if cfg!(windows) { format!("{tool}.exe") } else { tool.to_string() };
    let out = Command::new(tools.join(file))
        .args(args)
        .output()
        .map_err(|e| format!("{tool} konnte nicht gestartet werden ({e}). Bitte die App neu installieren."))?;
    let output = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let success = out.status.success();
    steps.push(BuildStep {
        name: name.to_string(),
        command: Some(format!("{tool} {}", args.join(" "))),
        success,
        output,
    });
    if success { Ok(()) } else { Err(format!("{name} fehlgeschlagen")) }
}

/// bannertool lehnt leere Texte ab.
fn or<'a>(value: &'a str, fallback: &'a str) -> &'a str {
    if value.trim().is_empty() { fallback } else { value }
}

fn package(
    p: &ProjectFile,
    title_id: &str,
    dir: &Path,
    tools: &Path,
    format: &str,
    steps: &mut Vec<BuildStep>,
    outputs: &mut Vec<String>,
) -> Result<(), String> {
    if !p.sources.is_empty() {
        return Err("Eigene C/C++-Dateien werden mit der fertigen Runtime noch nicht mitgebaut.".into());
    }
    let uid = unique_id(title_id)?;
    let out = dir.join("build");
    let romfs = out.join("romfs");
    let _ = fs::remove_dir_all(&romfs);
    io(&romfs, fs::create_dir_all(&romfs))?;
    io(&romfs, fs::write(romfs.join("project.o3dsdata"), p.export_runtime_data()))?;
    io(&romfs, fs::write(romfs.join("rules.o3dsdata"), p.export_rules_data()))?;
    for (key, path) in &p.assets.audio {
        let from = dir.join(path);
        io(&from, fs::copy(&from, romfs.join(format!("sfx_{key}.wav"))))?;
    }

    for (key, path) in &p.assets.sprites {
        let from = dir.join(path);
        if !from.is_file() {
            steps.push(BuildStep {
                name: format!("Sprite '{key}' fehlt, es wird ein Rechteck gezeichnet"),
                command: None,
                success: true,
                output: text(&from),
            });
            continue;
        }
        let data = io(&from, fs::read(&from))?;
        let texture = crate::texture::encode(&data).map_err(|e| format!("Sprite '{key}': {e}"))?;
        io(&romfs, fs::write(romfs.join(format!("sprite_{key}.bin")), texture))?;
    }

    let elf = text(&tools.join("runtime.elf"));
    let smdh = text(&out.join("icon.smdh"));
    let name = &p.project.name;
    let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    run(steps, "Icon erzeugen", tools, "bannertool", &args(&[
        "makesmdh", "-s", &p.project.display_name,
        "-l", or(&p.project.description, &p.project.display_name),
        "-p", or(&p.project.author, "Unbekannt"), "-i", &text(&dir.join(&p.cia_metadata.icon)), "-o", &smdh,
    ]))?;

    if format != "cia" {
        let target = text(&out.join(format!("{name}.3dsx")));
        run(steps, "3DSX erzeugen", tools, "3dsxtool", &args(&[
            &elf, &target, &format!("--smdh={smdh}"), &format!("--romfs={}", text(&romfs)),
        ]))?;
        outputs.push(target);
    }

    if format != "3dsx" {
        let audio: PathBuf = match &p.cia_metadata.banner_audio {
            Some(a) => dir.join(a),
            None => {
                let silent = out.join("silence.wav");
                io(&silent, fs::write(&silent, silent_wav()))?;
                silent
            }
        };
        let banner = text(&out.join("banner.bnr"));
        run(steps, "Banner erzeugen (256x128)", tools, "bannertool", &args(&[
            "makebanner", "-i", &text(&dir.join(&p.cia_metadata.banner)), "-a", &text(&audio), "-o", &banner,
        ]))?;
        let target = text(&out.join(format!("{name}.cia")));
        run(steps, "CIA paketieren", tools, "makerom", &args(&[
            "-f", "cia", "-o", &target, "-target", "t", "-exefslogo",
            "-rsf", &text(&tools.join("app.rsf")), "-elf", &elf, "-icon", &smdh, "-banner", &banner,
            &format!("-DTITLE={name}"), &format!("-DUID=0x{uid:X}"), &format!("-DROMFS={}", text(&romfs)),
        ]))?;
        outputs.push(target);
    }
    Ok(())
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let data = io(path, fs::read(path))?;
    Ok(format!("{:x}", Sha256::digest(&data)))
}

/// `_runtime_dir` bleibt nur für die bestehende Oberfläche erhalten.
pub fn build_project(project_path: &Path, _runtime_dir: &Path, format: &str) -> BuildReport {
    let toolchain = builder::detect_toolchain();
    let mut report = BuildReport {
        project: text(project_path),
        title_id: String::new(),
        format: format.to_string(),
        toolchain: toolchain.clone(),
        steps: Vec::new(),
        success: false,
        outputs: Vec::new(),
        timestamp: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
        checksums: Vec::new(),
    };
    let dir = match project_path.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => Path::new("."),
    };

    let result = (|| -> Result<(), String> {
        let p = ProjectFile::load(project_path)?;
        report.project = p.project.name.clone();
        report.title_id = p.cia_metadata.title_id.clone().unwrap_or_else(|| p.project.unique_id.clone());
        let check = builder::validate_build(&p, dir);
        if !check.is_ok() {
            return Err(check.errors.join("; "));
        }
        let tools = match (&toolchain.devkitpro, toolchain.is_complete()) {
            (Some(t), true) => PathBuf::from(t),
            _ => return Err(format!("In der App fehlen: {}", toolchain.missing.join(", "))),
        };
        let id = report.title_id.clone();
        package(&p, &id, dir, &tools, format, &mut report.steps, &mut report.outputs)
    })();

    match result {
        Ok(()) => report.success = true,
        Err(e) => report.steps.push(BuildStep { name: "Abbruch".into(), command: None, success: false, output: e }),
    }
    for out in &report.outputs {
        let path = Path::new(out);
        if let (Ok(hash), Some(name)) = (sha256_file(path), path.file_name()) {
            report.checksums.push((name.to_string_lossy().into_owned(), hash));
        }
    }
    if let Ok(json) = serde_json::to_string_pretty(&report) {
        let _ = fs::create_dir_all(dir.join("build"));
        let _ = fs::write(dir.join("build/build-report.json"), json);
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_homebrew_title_ids() {
        assert_eq!(unique_id("000400000F3D5000"), Ok(0xF3D50));
        assert!(unique_id("0004000000abcdef").is_err());
    }
}
