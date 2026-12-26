# Open3DS Maker Runtime

The C++ runtime for games built with Open3DS Maker. It is compiled with
**devkitPro / devkitARM** using **libctru** and **citro2d**.

## What it does (MVP)

- Initializes **both 3DS screens** as separate render targets:
  - **Top screen** (`GFX_TOP`): main game world
  - **Bottom screen** (`GFX_BOTTOM`): menu / status / touch button
- Reads **touchscreen input** (`hidTouchRead`) and maps it to game actions.
- Currently demonstrates one touch button on the bottom screen
  (rectangle at 10,10 80×40) that **toggles pause**; the player marker on the
  top screen greys out while paused.
- Exits on **Start + Select**.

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
