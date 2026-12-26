# Open3DS Maker

A free and open-source game builder for creating own 2D homebrew games for the Nintendo 3DS — exportable as installable **CIA** files (primary output) and **.3dsx** files (secondary output).

Built for beginners, hobby developers, and retro game developers who want to create their own playable games for a homebrew-enabled Nintendo 3DS without needing a full C/C++ development environment.

## Goals

- **CIA as primary output**: One-click build to an installable `.cia` file
- **.3dsx as secondary output**: For testing and alternative homebrew launch methods
- **Dual-screen + touch support mandatory**: Every project technically supports the top screen, bottom screen, and touchscreen
- **No cloud required**: Fully local. Optional local AI via LM Studio, never a requirement
- **Cross-platform desktop app**: macOS, Windows, Linux
- **Open project format**: Human-readable JSON, versioned, backward-compatible

## Target Platform

Nintendo 3DS homebrew, built with the free [devkitPro](https://devkitpro.org/) toolchain:

- **devkitARM** — GCC cross-compiler (ARMv6K)
- **libctru** — 3DS system library (HID, FS, GPU)
- **citro2d / citro3d** — 2D/3D graphics on the PICA200 GPU
- **makerom + bannertool + 3dsxtool** — CIA and 3DSX packaging

## Tech Stack

| Layer | Technology |
|---|---|
| Desktop app | [Tauri](https://tauri.app/) 2 |
| Frontend | React + TypeScript |
| Backend / Build logic | Rust |
| Project format | JSON (`.o3dsproj`), versioned |
| 3DS runtime | C++ with libctru + citro2d |
| Build toolchain | devkitPro (devkitARM) |

## Documentation

- [Getting Started](docs/getting-started.md) — Installation and first steps
- [Project Format](docs/project-format.md) — The `.o3dsproj` file format specification
- [3DS Build Pipeline](docs/3ds-build.md) — How CIA and 3DSX builds work

## Development Status

This project is in early development (MVP phase 1). The repository structure and project format are being established. The desktop app, editor, and build pipeline will follow in subsequent phases.

## License

MIT License — see [LICENSE](LICENSE).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Bug reports and feature requests are welcome via GitHub Issues.
