# Open3DS Maker — 3D Proof-of-Concept (citro3d)

Renders a rotating untextured cube on the top screen using **citro3d**.
Based on the official devkitPro `3ds-examples/gpu/textured_cube`, simplified
(no texture, no lighting).

> **Status: not compiled or tested.** The C code follows the official
> example's API, but the shader binaries must be generated and the build
> verified on a machine with devkitPro.

## Prerequisites

- devkitPro with `3ds-dev` (includes citro3d and **picasso**)
- Environment: `DEVKITPRO`, `DEVKITARM`, `PATH` as usual

## Building

The shaders must be compiled to binaries and embedded:

```bash
cd runtime/demo3d

# 1. Compile GLSL shaders to PICA200 binaries with picasso
picasso -o shader/vshader.shbin shader/v.glsl
picasso -o shader/dshader.shbin shader/d.glsl

# 2. Embed them as C arrays with bin2s (names must match main.cpp includes)
bin2s shader/vshader.shbin > source/shader_bin.v.s  # or generate shader_bin.h
bin2s shader/dshader.shbin > source/shader_bin.d.s
```

Then provide `source/shader_bin.h` declaring:

```c
extern const u8 vshader_shbin[];
extern const u32 vshader_shbin_size;
extern const u8 dshader_shbin[];
extern const u32 dshader_shbin_size;
```

and build with the usual devkitARM 3DS Makefile (link against `citro3d`).

Exactly how to generate `shader_bin.h`/`.s` depends on your bin2s version;
the names `vshader_shbin`/`dshader_shbin` must match `main.cpp`.

## Notes

- The cube rotates around Y and X each frame.
- Press **Start + Select** to exit.
- This is a proof of concept for the 3D runtime path; the game editor does
  not yet have a 3D mode.
