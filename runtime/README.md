# Open3DS Maker Runtime

The C++ runtime for games built with Open3DS Maker. It is compiled with
**devkitPro / devkitARM** using **libctru** and **citro2d**.

## What it does (MVP)

- Initializes **both 3DS screens** as separate render targets:
  - **Top screen** (`GFX_TOP`): main game world
  - **Bottom screen** (`GFX_BOTTOM`): menu / status / touch buttons
- Loads exported project data (`data/project.o3dsdata`) and renders the
  placed objects: platforms, collectibles, goal, player spawn.

## Controls

- **Move**: D-pad or Circle Pad (left/right)
- **Jump**: A or B (when on the ground)
- **Touch buttons**: `pause` toggles pause, `toggle_menu` opens/closes the
  menu, and `restart` reloads the level.
- **Start**: toggles pause; **Start + Select**: exit.

## Audio

The runtime includes a minimal audio system (`source/audio.cpp`, libctru
ndsp) that plays PCM 16-bit WAV files:

- `data/sfx_<name>.wav` — one-shot sound effect, triggered by a
  `play_sound` rule action with `{"sound":"<name>"}` params.
- Background music can be added by playing a looping WAV at startup.

Audio is **not yet compiled or tested** (no devkitPro in the sandbox).

## Game mechanics

- Gravity and jumping with platform collision (land on top of platforms).
- Collectibles are collected on overlap (shown as segments in the bottom
  status bar).
- Reaching the goal marks the level as won and shows a restart button.
- Enemies patrol horizontally and reset the player on collision.

## Building

Prerequisites: devkitPro with `3ds-dev` installed
(`sudo dkp-pacman -S 3ds-dev`), and these environment variables:

```bash
export DEVKITPRO=/opt/devkitpro
export DEVKITARM=$DEVKITPRO/devkitARM
export PATH=$DEVKITARM/bin:$DEVKITPRO/tools/bin:$PATH
```

Then:

```bash
cd runtime
make          # produces open3ds-runtime.3dsx
```

The resulting `.3dsx` can be run from the Homebrew Launcher. CIA packaging
is handled separately by the Open3DS Maker build pipeline (Phase 5).

## Project data

Exported game data (scenes, objects, sprites) will be placed in `data/` and
embedded into the build. This is not wired up yet — the runtime currently
runs a built-in demo scene.

## Status

Not yet compiled or tested on hardware/emulator. The build must be verified
on a machine with devkitPro installed (macOS/Linux/Windows). Do not assume
hardware compatibility until then.
