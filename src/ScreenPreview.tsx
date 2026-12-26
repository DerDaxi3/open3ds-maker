import type { Scene, Screens, SceneObject } from "./types";

const OBJECT_COLORS: Record<string, string> = {
  player_spawn: "#4cc9f0",
  platform: "#8d99ae",
  obstacle: "#6c757d",
  enemy_spawn: "#f72585",
  collectible: "#ffd166",
  goal: "#06d6a0",
  text: "#adb5bd",
  trigger: "#b5179e",
  music_source: "#9d4edd",
  sfx_source: "#9d4edd",
  collision_area: "rgba(255,255,255,0.25)",
  sprite: "#4cc9f0",
};

interface Props {
  screens: Screens;
  scene: Scene | undefined;
  selectedId: string | null;
  onSelect: (id: string) => void;
}

function ObjectView({
  obj,
  screenWidth,
  screenHeight,
  selected,
  onSelect,
}: {
  obj: SceneObject;
  screenWidth: number;
  screenHeight: number;
  selected: boolean;
  onSelect: () => void;
}) {
  const [x, y] = obj.position;
  const [w, h] = obj.size ?? [24, 24];
  const color = OBJECT_COLORS[obj.type] ?? "#adb5bd";
  return (
    <div
      className={`scene-object${selected ? " selected" : ""}`}
      style={{
        left: `${(x / screenWidth) * 100}%`,
        top: `${(y / screenHeight) * 100}%`,
        width: `${(w / screenWidth) * 100}%`,
        height: `${(h / screenHeight) * 100}%`,
        background: color,
      }}
      title={`${obj.id} (${obj.type})`}
      onClick={(e) => {
        e.stopPropagation();
        onSelect();
      }}
    />
  );
}

export default function ScreenPreview({ screens, scene, selectedId, onSelect }: Props) {
  const [topW, topH] = screens.top.resolution;
  const [botW, botH] = screens.bottom.resolution;
  const objects = scene?.objects ?? [];

  return (
    <div className="screen-previews">
      <div className="screen-block">
        <div className="screen-label">Top Screen — {screens.top.content} ({topW}×{topH})</div>
        <div className="screen-canvas top" style={{ aspectRatio: `${topW}/${topH}` }}>
          {objects.map((o) => (
            <ObjectView
              key={o.id}
              obj={o}
              screenWidth={topW}
              screenHeight={topH}
              selected={o.id === selectedId}
              onSelect={() => onSelect(o.id)}
            />
          ))}
          {objects.length === 0 && <div className="screen-empty">Keine Objekte</div>}
        </div>
      </div>

      <div className="screen-block">
        <div className="screen-label">
          Bottom Screen (Touch) — {screens.bottom.content} ({botW}×{botH})
        </div>
        <div className="screen-canvas bottom" style={{ aspectRatio: `${botW}/${botH}` }}>
          {screens.bottom.touch_enabled &&
            screens.bottom.touch_regions.map((region) => {
              const [x, y, w, h] = region.rect;
              return (
                <div
                  key={region.id}
                  className="touch-region"
                  style={{
                    left: `${(x / botW) * 100}%`,
                    top: `${(y / botH) * 100}%`,
                    width: `${(w / botW) * 100}%`,
                    height: `${(h / botH) * 100}%`,
                  }}
                  title={`${region.id} → ${region.action}`}
                >
                  {region.id}
                </div>
              );
            })}
          {!screens.bottom.touch_enabled && (
            <div className="screen-empty">Touch deaktiviert</div>
          )}
        </div>
      </div>
    </div>
  );
}
