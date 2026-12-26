import pathlib
from PIL import Image

def sub(f, old, new):
    p = pathlib.Path(f); s = p.read_text(); assert old in s, (f, old)
    p.write_text(s.replace(old, new, 1))

sub('src-tauri/src/lib.rs', 'pub mod project;\n', 'pub mod project;\npub mod texture;\n')
sub('src-tauri/Cargo.toml', 'sha2 = "0.10"\n', 'sha2 = "0.10"\npng = "0.17"\n')
sub('src-tauri/src/pipeline.rs', '    let elf = text(&tools.join("runtime.elf"));\n', '''    for (key, path) in &p.assets.sprites {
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
''')
sub('src-tauri/src/project.rs', '                    o.id, o.object_type, o.position[0], o.position[1], o.layer, w, h\n                ));\n', '''                    o.id, o.object_type, o.position[0], o.position[1], o.layer, w, h
                ));
                if let Some(key) = &o.sprite {
                    out.push_str(&format!("sprite {} {}\\n", o.id, key));
                }
''')

h = 'runtime/source/game.h'
sub(h, 'struct TouchBinding {', 'struct Enemy {\n    std::string id;\n    float x = 0, y = 0, w = 24, h = 24;\n    float startX = 0, dir = 1;\n};\n\nstruct TouchBinding {')
sub(h, '    std::vector<RuntimeObject> goals;\n', '    std::vector<RuntimeObject> goals;\n    std::vector<RuntimeObject> decor;\n    std::vector<Enemy> enemies;\n    std::map<std::string, std::string> spriteKeys; // object id -> sprite\n    std::string playerId;\n    float spawnX = 50, spawnY = 180;\n\n    void updateEnemies();\n    void drawObject(const std::string& id, float x, float y, float w, float h, u32 color);\n')

g = 'runtime/source/game.cpp'
sub(g, '#include "game.h"', '#include "game.h"\n#include "sprites.h"')
sub(g, 'void Game::shutdown() {\n', 'void Game::shutdown() {\n    sprites::freeAll();\n')
sub(g, '    goals.clear();\n', '    goals.clear();\n    decor.clear();\n    enemies.clear();\n    spriteKeys.clear();\n')
sub(g, '        } else if (tag == "object") {', '        } else if (tag == "sprite") {\n            std::string id, key;\n            ss >> id >> key;\n            spriteKeys[id] = key;\n        } else if (tag == "object") {')
sub(g, '                player.y = o.y - player.h; // spawn sits on top of this point\n', '''                player.y = o.y - player.h; // spawn sits on top of this point
                playerId = o.id;
                spawnX = player.x;
                spawnY = player.y;
            } else if (o.type == "enemy_spawn") {
                Enemy e;
                e.id = o.id;
                e.x = e.startX = o.x;
                e.y = o.y;
                e.w = o.w;
                e.h = o.h;
                enemies.push_back(e);
            } else if (o.type == "sprite") {
                decor.push_back(o);
''')
sub(g, 'void Game::update(u32', '''// Gegner laufen 80 Pixel hin und her; Berührung setzt die Figur zurück.
void Game::updateEnemies() {
    if (player.won || paused) return;
    for (auto& e : enemies) {
        e.x += e.dir;
        if (e.x >= e.startX + 80) e.dir = -1;
        if (e.x <= e.startX) e.dir = 1;
        if (overlaps(player.x, player.y, player.w, player.h, e.x, e.y, e.w, e.h)) {
            player.x = spawnX;
            player.y = spawnY;
            player.vy = 0;
        }
    }
}

void Game::drawObject(const std::string& id, float x, float y, float w, float h, u32 color) {
    auto it = spriteKeys.find(id);
    if (it != spriteKeys.end() && sprites::draw(it->second, (int)x, (int)y, w, h)) return;
    C2D_DrawRectSolid((int)x, (int)y, 0, (int)w, (int)h, color);
}

void Game::update(u32''')
sub(g, '    updatePlayer(keysHeld, circleDX);\n', '    updatePlayer(keysHeld, circleDX);\n    updateEnemies();\n')
sub(g, '        for (const auto& p : platforms) {\n            C2D_DrawRectSolid((int)p.x, (int)p.y, 0, (int)p.w, (int)p.h, colorForType(p.type));', '        for (const auto& d : decor) {\n            drawObject(d.id, d.x, d.y, d.w, d.h, C2D_Color32f(0.3f, 0.3f, 0.4f, 1.0f));\n        }\n        for (const auto& p : platforms) {\n            drawObject(p.id, p.x, p.y, p.w, p.h, colorForType(p.type));')
sub(g, '                C2D_DrawRectSolid((int)c.x, (int)c.y, 0, (int)c.w, (int)c.h,\n                                  C2D_Color32f(1.0f, 0.82f, 0.4f, 1.0f));', '                drawObject(c.id, c.x, c.y, c.w, c.h, C2D_Color32f(1.0f, 0.82f, 0.4f, 1.0f));')
sub(g, '            C2D_DrawRectSolid((int)g.x, (int)g.y, 0, (int)g.w, (int)g.h, colorForType(g.type));', '            drawObject(g.id, g.x, g.y, g.w, g.h, colorForType(g.type));')
sub(g, '        C2D_DrawRectSolid((int)player.x, (int)player.y, 0, (int)player.w, (int)player.h,\n                          playerColor);', '        for (const auto& e : enemies) {\n            drawObject(e.id, e.x, e.y, e.w, e.h, C2D_Color32f(0.9f, 0.25f, 0.3f, 1.0f));\n        }\n        drawObject(playerId, player.x, player.y, player.w, player.h, playerColor);')

# Sprite-Auswahl im Editor
e = pathlib.Path('src/Editor.tsx')
s = e.read_text()
i = s.index('onChange={(e) => updateSelected({ layer: Number(e.currentTarget.value) })}')
j = s.index('</label>', i) + len('</label>')
s = s[:j] + '''
              <label>
                Sprite
                <select
                  value={selected.sprite ?? ""}
                  onChange={(e) => updateSelected({ sprite: e.currentTarget.value || undefined })}
                >
                  <option value="">(Rechteck)</option>
                  {Object.keys(present.assets.sprites).map((key) => (
                    <option key={key} value={key}>{key}</option>
                  ))}
                </select>
              </label>''' + s[j:]
e.write_text(s)

# Beispielspiel: Sprites und ein Gegner
folder = pathlib.Path('examples/minimal-project/assets/sprites'); folder.mkdir(parents=True, exist_ok=True)
def art(name, rows, colors):
    img = Image.new('RGBA', (len(rows[0]), len(rows)), (0, 0, 0, 0))
    for y, row in enumerate(rows):
        for x, c in enumerate(row):
            if c != '.': img.putpixel((x, y), colors[c])
    img.resize((img.width * 2, img.height * 2), Image.NEAREST).save(folder / f'{name}.png')
art('player', ['....hhhh....', '...hhhhhh...', '...hssssh...', '...sesses...', '...ssssss...', '....ssss....', '..rrrrrrrr..', '.srrrrrrrrs.', '.s.rrrrrr.s.', '...bbbbbb...', '...bb..bb...', '..kkk..kkk..'],
    dict(h=(90, 50, 20, 255), s=(245, 200, 160, 255), e=(20, 20, 40, 255), r=(220, 60, 60, 255), b=(50, 90, 200, 255), k=(40, 30, 30, 255)))
art('coin', ['..yyyy..', '.yooooy.', 'yoowwooy', 'yoowoooy', 'yoowoooy', 'yooooooy', '.yooooy.', '..yyyy..'],
    dict(y=(200, 140, 0, 255), o=(255, 205, 40, 255), w=(255, 245, 180, 255)))

import json
pf = pathlib.Path('examples/minimal-project/project.o3dsproj')
project = json.loads(pf.read_text())
objects = project['scenes'][0]['objects']
for o in objects:
    if o['id'] == 'player_start': o['sprite'] = 'player'
    if o['id'] == 'coin_1': o['sprite'] = 'coin'
enemy = dict(next(o for o in objects if o['id'] == 'platform_1'))
enemy.update(id='enemy_1', type='enemy_spawn', position=[230, 176], size=[24, 24])
enemy.pop('sprite', None)
objects.append(enemy)
pf.write_text(json.dumps(project, indent=2) + '\n')
