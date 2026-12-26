# Open3DS Maker Project Format (`.o3dsproj`)

The `.o3dsproj` file is a human-readable JSON document that stores everything needed to build a Nintendo 3DS homebrew game: metadata, scenes, objects, assets, input mappings, screen assignments, and build settings.

## Design Principles

- **Human-readable**: Plain JSON, inspectable and versionable outside the editor
- **Versioned**: A `format_version` field enables migrations when new fields are added
- **Backward-compatible**: New fields are optional; old projects keep working
- **Separable**: CIA metadata is stored independently from game content

## File Extension

`.o3dsproj` — a plain `.json` file with a project-specific extension.

## Top-Level Structure

```json
{
  "format_version": "1.0",
  "project": { ... },
  "cia_metadata": { ... },
  "screens": { ... },
  "scenes": [ ... ],
  "assets": { ... },
  "input": { ... },
  "build": { ... }
}
```

## Field Reference

### `format_version` (string, required)

Semantic version of the project format, e.g. `"1.0"`. Used for migration logic. Never change this value manually — the editor updates it.

### `project` (object, required)

| Field | Type | Description |
|---|---|---|
| `name` | string | Internal project name (used for folder and file names) |
| `display_name` | string | Visible game title shown on the 3DS home menu |
| `author` | string | Developer / author name |
| `version` | string | Game version, e.g. `"1.0.0"` |
| `description` | string | Short game description |
| `unique_id` | string | Unique title ID (8 hex chars, e.g. `"0004000000123400"`). Must be unique per project. |
| `product_code` | string | 4-char product code, e.g. `"OTM0"` |

### `cia_metadata` (object, required)

CIA packaging metadata. Used by `bannertool` and `makerom`.

| Field | Type | Description |
|---|---|---|
| `icon` | string | Path to 48×48 PNG icon (relative to project root) |
| `banner` | string | Path to banner image (wide PNG, e.g. 800×340) |
| `banner_audio` | string \| null | Path to banner audio (WAV, 32 kHz stereo, max 3 s) |
| `title_id` | string | Title ID for the CIA (defaults to `project.unique_id`) |
| `logo` | string \| null | Path to logo image |

### `screens` (object, required)

Defines what appears on each 3DS screen. **Both screens and touch must be configured — the build fails without valid assignments.**

```json
{
  "top": {
    "resolution": [400, 240],
    "content": "game_world"
  },
  "bottom": {
    "resolution": [320, 240],
    "content": "menu",
    "touch_enabled": true,
    "touch_regions": [
      { "id": "btn_pause", "rect": [10, 10, 100, 50], "action": "pause" }
    ]
  }
}
```

| Field | Type | Description |
|---|---|---|
| `top` | object | Top screen configuration (main game world) |
| `bottom` | object | Bottom screen configuration (menus, status, touch) |
| `top.resolution` | [int, int] | Screen resolution (fixed: 400×240 for 3DS) |
| `bottom.resolution` | [int, int] | Screen resolution (fixed: 320×240 for 3DS) |
| `top.content` | string | Content key for top screen |
| `bottom.content` | string | Content key for bottom screen |
| `bottom.touch_enabled` | bool | Whether touch input is processed |
| `bottom.touch_regions` | array | Touch regions mapped to game actions |

### `scenes` (array, required)

Game scenes / levels. Each scene contains objects with positions, sprites, collisions, and behaviors.

### `assets` (object, required)

References to imported assets: sprites, tilesets, audio files. Paths are relative to the project's `assets/` folder.

### `input` (object, required)

Input mapping for 3DS controls: D-pad, Circle Pad, A/B/X/Y, L/R, Start/Select, and touch.

```json
{
  "move": "circle_pad",
  "jump": "button_b",
  "interact": "button_a",
  "pause": "button_start"
}
```

### `build` (object, required)

Build settings: target format(s), output folder, toolchain paths.

```json
{
  "outputs": ["cia", "3dsx"],
  "output_dir": "build/",
  "default_output": "cia"
}
```

## Migration Strategy

When a new format version introduces fields:

1. New fields are **optional** with sensible defaults
2. The editor detects `format_version` and runs migrations automatically
3. Old projects are upgraded in place on next save (with backup)
4. `format_version` is only changed by the editor, never by hand
