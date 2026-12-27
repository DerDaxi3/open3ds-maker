#include "game.h"
#include "audio.h"

#include <fstream>
#include <sstream>

// User-code hooks. User-provided C/C++ files (staged into source/ by the
// build pipeline) may define these; they are weak symbols so the runtime
// links even when they are not defined.
extern "C" {
    void user_init() __attribute__((weak));
    void user_update() __attribute__((weak));
    // Global counter that user C/C++ code can modify; the runtime renders it
    // on the bottom screen so user code has a visible effect.
    int user_counter = 0;
}

void Game::init() {
    top = C2D_CreateScreenTarget(GFX_TOP, GFX_LEFT);
    bottom = C2D_CreateScreenTarget(GFX_BOTTOM, GFX_LEFT);
    C2D_Prepare();
    if (user_init) user_init();
}

void Game::shutdown() {
    if (top) C3D_RenderTargetFree(top);
    if (bottom) C3D_RenderTargetFree(bottom);
    top = nullptr;
    bottom = nullptr;
}

bool Game::overlaps(float ax, float ay, float aw, float ah,
                    float bx, float by, float bw, float bh) {
    return ax < bx + bw && ax + aw > bx && ay < by + bh && ay + ah > by;
}

bool Game::loadData(const char* path) {
    std::ifstream in(path);
    if (!in) return false;

    platforms.clear();
    collectibles.clear();
    goals.clear();
    enemies.clear();
    touchBindings.clear();
    dataPath = path;
    spawnX = player.x;
    spawnY = player.y;

    std::string line;
    while (std::getline(in, line)) {
        if (line.empty() || line[0] == '#') continue;
        std::istringstream ss(line);
        std::string tag;
        ss >> tag;

        if (tag == "screen") {
            std::string which;
            ss >> which;
            if (which == "top") {
                std::string content;
                ss >> content >> topW >> topH;
            } else if (which == "bottom") {
                std::string content;
                ss >> content >> bottomW >> bottomH;
            }
        } else if (tag == "touch") {
            TouchBinding t;
            ss >> t.id >> t.action >> t.x >> t.y >> t.w >> t.h;
            touchBindings.push_back(t);
        } else if (tag == "object") {
            RuntimeObject o;
            ss >> o.id >> o.type >> o.x >> o.y >> o.layer >> o.w >> o.h;
            if (o.type == "platform" || o.type == "obstacle") {
                platforms.push_back(o);
            } else if (o.type == "collectible") {
                Collectible c;
                c.id = o.id;
                c.x = o.x;
                c.y = o.y;
                c.w = o.w > 0 ? o.w : 16;
                c.h = o.h > 0 ? o.h : 16;
                collectibles.push_back(c);
            } else if (o.type == "goal") {
                goals.push_back(o);
            } else if (o.type == "enemy_spawn") {
                Enemy e;
                e.id = o.id;
                e.x = e.startX = o.x;
                e.y = o.y;
                e.w = o.w;
                e.h = o.h;
                enemies.push_back(e);
            } else if (o.type == "player_spawn") {
                player.x = o.x;
                player.y = o.y - player.h;
                spawnX = player.x;
                spawnY = player.y;
            }
        }
        // "scene", "format" and unknown records are ignored.
    }
    loaded = true;
    return true;
}

bool Game::loadRules(const char* path) {
    std::ifstream in(path);
    if (!in) return false;

    rules.clear();
    std::string line;
    while (std::getline(in, line)) {
        if (line.empty() || line[0] == '#') continue;
        std::istringstream ss(line);
        std::string tag;
        ss >> tag;

        if (tag == "rule") {
            Rule r;
            ss >> r.id >> r.event >> r.target;
            if (r.target == "-") r.target = "";
            rules.push_back(r);
        } else if (tag == "action") {
            std::string ruleId, type;
            ss >> ruleId >> type;
            std::string params;
            std::getline(ss, params);
            // Trim leading whitespace, keep the raw JSON payload.
            size_t start = params.find_first_not_of(' ');
            params = start == std::string::npos ? "" : params.substr(start);
            for (auto& r : rules) {
                if (r.id == ruleId) {
                    r.actions.push_back({type, params});
                    break;
                }
            }
        }
    }
    return true;
}

void Game::executeAction(const RuleAction& action) {
    if (action.type == "pause_game") {
        paused = !paused;
    } else if (action.type == "play_sound") {
        // Minimal extraction of {"sound":"name"} from the params JSON.
        std::string name = "sfx";
        size_t pos = action.params.find("\"sound\"");
        if (pos != std::string::npos) {
            size_t colon = action.params.find(':', pos);
            size_t q1 = action.params.find('"', colon == std::string::npos ? pos : colon);
            size_t q2 = q1 == std::string::npos ? std::string::npos : action.params.find('"', q1 + 1);
            if (q1 != std::string::npos && q2 != std::string::npos) {
                name = action.params.substr(q1 + 1, q2 - q1 - 1);
            }
        }
        std::string path = std::string("data/sfx_") + name + ".wav";
        audio::playWav(path.c_str(), false);
    } else if (action.type == "change_scene") {
        // Scene switching is added in a later phase.
    } else if (action.type == "set_variable" || action.type == "increase_variable" ||
               action.type == "decrease_variable") {
        // Parameter-driven variables are evaluated in a later phase; the
        // action is accepted here so rules keep validating and exporting.
    }
    // Other action types are accepted but not yet executed.
}

void Game::fireEvent(const std::string& event, const std::string& target) {
    for (const auto& rule : rules) {
        if (rule.event != event) continue;
        if (!rule.target.empty() && rule.target != target) continue;
        for (const auto& action : rule.actions) {
            executeAction(action);
        }
    }
}

void Game::updatePlayer(u32 keysHeld, int circleDX) {
    if (player.won || paused) return;

    // Horizontal movement: D-pad or circle pad.
    int move = 0;
    if (keysHeld & KEY_LEFT || circleDX < -40) move -= 1;
    if (keysHeld & KEY_RIGHT || circleDX > 40) move += 1;
    player.vx = (float)move * MOVE_SPEED;
    player.x += player.vx;
    if (player.x < 0) player.x = 0;
    if (player.x + player.w > (float)topW) player.x = (float)topW - player.w;

    // Jump.
    if ((keysHeld & (KEY_A | KEY_B)) && player.onGround) {
        player.vy = -JUMP_VELOCITY;
        player.onGround = false;
    }

    // Gravity.
    player.vy += GRAVITY;
    if (player.vy > MAX_FALL) player.vy = MAX_FALL;
    float prevBottom = player.y + player.h;
    player.y += player.vy;

    // Land on platforms (only when falling onto their top).
    player.onGround = false;
    float playerBottom = player.y + player.h;
    for (const auto& p : platforms) {
        bool horizontal = player.x + player.w > p.x && player.x < p.x + p.w;
        bool crossingTop = player.vy >= 0 && playerBottom >= p.y && prevBottom <= p.y + 4;
        if (horizontal && crossingTop) {
            player.y = p.y - player.h;
            player.vy = 0;
            player.onGround = true;
            playerBottom = player.y + player.h;
        }
    }

    // Floor at the bottom of the top screen.
    if (player.y + player.h >= (float)topH) {
        player.y = (float)topH - player.h;
        player.vy = 0;
        player.onGround = true;
    }

    // Collectibles.
    for (auto& c : collectibles) {
        if (!c.collected &&
            overlaps(player.x, player.y, player.w, player.h, c.x, c.y, c.w, c.h)) {
            c.collected = true;
            player.collected++;
            fireEvent("collect_item", c.id);
        }
    }

    // Goal.
    for (const auto& g : goals) {
        if (overlaps(player.x, player.y, player.w, player.h, g.x, g.y, g.w, g.h)) {
            player.won = true;
        }
    }
}

void Game::updateEnemies() {
    if (player.won || paused || menuOpen) return;
    for (auto& e : enemies) {
        e.x += e.dir;
        if (e.x >= e.startX + 80) e.dir = -1;
        if (e.x <= e.startX) e.dir = 1;
        if (overlaps(player.x, player.y, player.w, player.h, e.x, e.y, e.w, e.h)) {
            player.x = spawnX;
            player.y = spawnY;
            player.vy = 0;
            fireEvent("collision_enemy", e.id);
        }
    }
}

void Game::restart() {
    player = Player();
    variables.clear();
    paused = false;
    menuOpen = false;
    if (!dataPath.empty()) loadData(dataPath.c_str());
}

void Game::update(u32 keysHeld, int circleDX, bool touched, int touchX, int touchY) {
    updatePlayer(keysHeld, circleDX);
    updateEnemies();
    if (user_update) user_update();

    if (!touched) return;
    if ((menuOpen || player.won) && touchX >= 90 && touchX <= 230 && touchY >= 110 && touchY <= 160) {
        restart();
        return;
    }
    for (const auto& t : touchBindings) {
        if (touchX >= t.x && touchX <= t.x + t.w && touchY >= t.y && touchY <= t.y + t.h) {
            if (t.action == "pause") {
                togglePause();
                toggleCount++;
            } else if (t.action == "toggle_menu") {
                menuOpen = !menuOpen;
                paused = menuOpen;
            } else if (t.action == "restart") {
                restart();
            }
        }
    }
}

static u32 colorForType(const std::string& type) {
    if (type == "platform") return C2D_Color32f(0.55f, 0.6f, 0.68f, 1.0f);
    if (type == "obstacle") return C2D_Color32f(0.42f, 0.45f, 0.5f, 1.0f);
    if (type == "goal") return C2D_Color32f(0.02f, 0.84f, 0.62f, 1.0f);
    return C2D_Color32f(0.68f, 0.71f, 0.74f, 1.0f);
}

void Game::render() {
    // --- Top screen: main game world ---
    C2D_TargetClear(top, C2D_Color32f(0.05f, 0.08f, 0.15f, 1.0f));
    C2D_SceneBegin(top);

    if (!loaded) {
        // Demo fallback when no data file was loaded.
        C2D_DrawRectSolid(0, 200, 0, 400, 40, C2D_Color32f(0.55f, 0.6f, 0.68f, 1.0f));
        C2D_DrawRectSolid((int)player.x, (int)player.y, 0, (int)player.w, (int)player.h,
                          C2D_Color32f(0.3f, 0.79f, 0.94f, 1.0f));
    } else {
        for (const auto& p : platforms) {
            C2D_DrawRectSolid((int)p.x, (int)p.y, 0, (int)p.w, (int)p.h, colorForType(p.type));
        }
        for (const auto& c : collectibles) {
            if (!c.collected) {
                C2D_DrawRectSolid((int)c.x, (int)c.y, 0, (int)c.w, (int)c.h,
                                  C2D_Color32f(1.0f, 0.82f, 0.4f, 1.0f));
            }
        }
        for (const auto& g : goals) {
            C2D_DrawRectSolid((int)g.x, (int)g.y, 0, (int)g.w, (int)g.h, colorForType(g.type));
        }
        for (const auto& e : enemies) {
            C2D_DrawRectSolid((int)e.x, (int)e.y, 0, (int)e.w, (int)e.h,
                              C2D_Color32f(0.9f, 0.25f, 0.3f, 1.0f));
        }
        u32 playerColor = paused ? C2D_Color32f(0.5f, 0.5f, 0.5f, 1.0f)
                                 : C2D_Color32f(0.3f, 0.79f, 0.94f, 1.0f);
        C2D_DrawRectSolid((int)player.x, (int)player.y, 0, (int)player.w, (int)player.h,
                          playerColor);
        if (player.won) {
            C2D_DrawRectSolid(0, 0, 0, topW, topH, C2D_Color32f(0.02f, 0.5f, 0.3f, 0.35f));
        }
    }

    // --- Bottom screen: menu / status + touch buttons ---
    C2D_TargetClear(bottom, C2D_Color32f(0.1f, 0.1f, 0.18f, 1.0f));
    C2D_SceneBegin(bottom);

    if (touchBindings.empty()) {
        u32 btnColor = paused ? C2D_Color32f(1.0f, 0.82f, 0.4f, 1.0f)
                              : C2D_Color32f(0.97f, 0.15f, 0.52f, 1.0f);
        C2D_DrawRectSolid(10, 10, 0, 80, 40, btnColor);
    } else {
        for (const auto& t : touchBindings) {
            u32 color = C2D_Color32f(0.97f, 0.15f, 0.52f, 1.0f);
            if (t.action == "pause" && paused) {
                color = C2D_Color32f(1.0f, 0.82f, 0.4f, 1.0f);
            }
            C2D_DrawRectSolid(t.x, t.y, 0, t.w, t.h, color);
        }
    }

    // User-code indicator: a square whose X position follows user_counter,
    // so user C/C++ code has a visible effect on the bottom screen.
    int ux = (user_counter * 4) % bottomW;
    C2D_DrawRectSolid(ux, 100, 0, 20, 20, C2D_Color32f(0.3f, 0.79f, 0.94f, 1.0f));

    // Status bar: collected count and pause state (as colored segments).
    C2D_DrawRectSolid(0, bottomH - 20, 0, bottomW, 20, C2D_Color32f(0.2f, 0.2f, 0.3f, 1.0f));
    int segs = player.collected > 5 ? 5 : player.collected;
    for (int i = 0; i < segs; i++) {
        C2D_DrawRectSolid(6 + i * 14, bottomH - 16, 0, 10, 12,
                          C2D_Color32f(1.0f, 0.82f, 0.4f, 1.0f));
    }
    if (player.won) {
        C2D_DrawRectSolid(0, 0, 0, bottomW, bottomH, C2D_Color32f(0.02f, 0.5f, 0.3f, 0.4f));
    }
    if (menuOpen || player.won) {
        C2D_DrawRectSolid(90, 110, 0, 140, 50, C2D_Color32f(0.02f, 0.5f, 0.3f, 1.0f));
    }
}
