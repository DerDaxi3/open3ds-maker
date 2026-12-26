import { useRef, useState } from "react";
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
  onObjectMove: (id: string, x: number, y: number) => void;
}

function ObjectView({
  obj,
  screenWidth,
  screenHeight,
  selected,
  onPointerDown,
}: {
  obj: SceneObject;
  screenWidth: number;
  screenHeight: number;
  selected: boolean;
  onPointerDown: (e: React.PointerEvent) => void;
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
      title={`${obj.id} (${obj.type}) — ziehe zum Bewegen`}
      onPointerDown={onPointerDown}
    />
  );
}

export default function ScreenPreview({ screens, scene, selectedId, onSelect, onObjectMove }: Props) {
  const [topW, topH] = screens.top.resolution;
  const [botW, botH] = screens.bottom.resolution;
  const objects = scene?.objects ?? [];
  const topRef = useRef<HTMLDivElement>(null);
  const [dragId, setDragId] = useState<string | null>(null);

  function handleObjectPointerDown(e: React.PointerEvent, id: string) {
    e.stopPropagation();
    onSelect(id);
    setDragId(id);
    (e.target as HTMLElement).setPointerCapture(e.pointerId);
  }

  function handlePointerMove(e: React.PointerEvent) {
    if (!dragId || !topRef.current) return;
    const rect = topRef.current.getBoundingClientRect();
    const x = ((e.clientX - rect.left) / rect.width) * topW;
    const y = ((e.clientY - rect.top) / rect.height) * topH;
    onObjectMove(dragId, Math.max(0, x), Math.max(0, y));
  }

  function handlePointerUp() {
    setDragId(null);
  }

  return (
    <div className="screen-previews">
      <div className="screen-block">
        <div className="screen-label">Top Screen — {screens.top.content} ({topW}×{topH})</div>
        <div
          ref={topRef}
          className="screen-canvas top"
          style={{ aspectRatio: `${topW}/${topH}` }}
          onPointerMove={handlePointerMove}
          onPointerUp={handlePointerUp}
        >
          {objects.map((o) => (
            <ObjectView
              key={o.id}
              obj={o}
              screenWidth={topW}
              screenHeight={topH}
              selected={o.id === selectedId}
              onPointerDown={(e) => handleObjectPointerDown(e, o.id)}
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
