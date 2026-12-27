// TypeScript mirrors of the Rust model in src-tauri/src/project.rs.
// Keep field names in sync with project-format/schema.json.

export interface TouchRegion {
  id: string;
  rect: [number, number, number, number]; // [x, y, w, h]
  action: string;
}

export interface ScreenConfig {
  resolution: [number, number];
  content: string;
}

export interface BottomScreenConfig extends ScreenConfig {
  touch_enabled: boolean;
  touch_regions: TouchRegion[];
}

export interface Screens {
  top: ScreenConfig;
  bottom: BottomScreenConfig;
}

export interface SceneObject {
  id: string;
  type: string;
  position: [number, number];
  size?: [number, number];
  layer: number;
  sprite?: string;
  properties?: Record<string, unknown>;
}

export interface Scene {
  id: string;
  name: string;
  objects: SceneObject[];
}

export interface ProjectMeta {
  name: string;
  display_name: string;
  author: string;
  version: string;
  description: string;
  unique_id: string;
  product_code: string;
}

export interface CiaMetadata {
  icon: string;
  banner: string;
  banner_audio: string | null;
  title_id: string | null;
  logo: string | null;
}

export interface Assets {
  sprites: Record<string, string>;
  tilesets: Record<string, string>;
  audio: Record<string, string>;
}

export interface InputConfig {
  move: string;
  jump: string;
  interact: string | null;
  pause: string | null;
}

export interface BuildConfig {
  outputs: string[];
  output_dir: string;
  default_output: string;
}

export interface Action {
  action: string;
  params: Record<string, unknown>;
}

export interface EventRule {
  id: string;
  event: string;
  target: string;
  actions: Action[];
}

export interface SourceFile {
  path: string;
  language: string;
}

export interface ProjectFile {
  format_version: string;
  project: ProjectMeta;
  cia_metadata: CiaMetadata;
  screens: Screens;
  scenes: Scene[];
  assets: Assets;
  input: InputConfig;
  build: BuildConfig;
  rules: EventRule[];
  sources: SourceFile[];
}

export interface ToolchainInfo {
  devkitpro: string | null;
  devkitarm: string | null;
  tools: [string, string][];
  missing: string[];
}

export interface BuildValidation {
  errors: string[];
  warnings: string[];
}

export interface BuildStep {
  name: string;
  command: string | null;
  success: boolean;
  output: string;
}

export interface BuildReport {
  project: string;
  title_id: string;
  format: string;
  toolchain: ToolchainInfo;
  steps: BuildStep[];
  success: boolean;
  outputs: string[];
}

export const OBJECT_TYPES = [
  "player_spawn",
  "platform",
  "obstacle",
  "enemy_spawn",
  "collectible",
  "goal",
  "text",
  "trigger",
  "music_source",
  "sfx_source",
  "collision_area",
  "sprite",
] as const;
