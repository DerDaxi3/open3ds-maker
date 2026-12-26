#include "game.h"

#include <fstream>
#include <sstream>

void Game::init() {
    // Create a render target bound to each physical screen.
    top = C2D_CreateScreenTarget(GFX_TOP, GFX_LEFT);
    bottom = C2D_CreateScreenTarget(GFX_BOTTOM, GFX_LEFT);
    C2D_Prepare();
}

void Game::shutdown() {
    if (top) C3D_RenderTargetFree(top);
    if (bottom) C3D_RenderTargetFree(bottom);
    top = nullptr;
    bottom = nullptr;
}

static u32 colorForType(const std::string& type) {
    if (type == "player_spawn" || type == "sprite") return C2D_Color32f(0.3f, 0.79f, 0.94f, 1.0f);
    if (type == "platform") return C2D_Color32f(0.55f, 0.6f, 0.68f, 1.0f);
    if (type == "obstacle") return C2D_Color32f(0.42f, 0.45f, 0.5f, 1.0f);
    if (type == "enemy_spawn") return C2D_Color32f(0.97f, 0.15f, 0.52f, 1.0f);
    if (type == "collectible") return C2D_Color32f(1.0f, 0.82f, 0.4f, 1.0f);
    if (type == "goal") return C2D_Color32f(0.02f, 0.84f, 0.62f, 1.0f);
    if (type == "collision_area") return C2D_Color32f(0.7f, 0.7f, 0.7f, 0.4f);
    return C2D_Color32f(0.68f, 0.71f, 0.74f, 1.0f);
}

bool Game::loadData(const char* path) {
    std::ifstream in(path);
    if (!in) return false;

    objects.clear();
    touchBindings.clear();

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
                ss >> topContent >> topW >> topH;
            } else if (which == "bottom") {
                ss >> bottomContent >> bottomW >> bottomH;
            }
        } else if (tag == "touch") {
            TouchBinding t;
            ss >> t.id >> t.action >> t.x >> t.y >> t.w >> t.h;
            touchBindings.push_back(t);
        } else if (tag == "scene") {
            std::string id, name;
            ss >> id >> name; // scene header; objects follow as their own records
        } else if (tag == "object") {
            RuntimeObject o;
            ss >> o.id >> o.type >> o.x >> o.y >> o.layer >> o.w >> o.h;
            objects.push_back(o);
        }
        // "format" and unknown records are ignored for forward compatibility.
    }
    return true;
}

void Game::update(bool touched, int touchX, int touchY, u32 keysDown) {
    (void)keysDown;
    if (!touched) return;

    for (const auto& t : touchBindings) {
        if (touchX >= t.x && touchX <= t.x + t.w && touchY >= t.y && touchY <= t.y + t.h) {
            if (t.action == "pause") {
                paused = !paused;
                toggleCount++;
            }
            // Other actions (toggle_menu, etc.) are added in later phases.
        }
    }
}

void Game::render() {
    // --- Top screen: main game world ---
    C2D_TargetClear(top, C2D_Color32f(0.05f, 0.08f, 0.15f, 1.0f));
    C2D_SceneBegin(top);

    if (objects.empty()) {
        // Demo fallback when no data file was loaded.
        C2D_DrawRectSolid(0, 200, 0, 400, 40, C2D_Color32f(0.55f, 0.6f, 0.68f, 1.0f));
        u32 playerColor = paused ? C2D_Color32f(0.5f, 0.5f, 0.5f, 1.0f)
                                 : C2D_Color32f(0.3f, 0.79f, 0.94f, 1.0f);
        C2D_DrawRectSolid(50, 180, 0, 24, 24, playerColor);
    } else {
        for (const auto& o : objects) {
            u32 color = colorForType(o.type);
            if (o.type == "player_spawn" && paused) {
                color = C2D_Color32f(0.5f, 0.5f, 0.5f, 1.0f);
            }
            C2D_DrawRectSolid((int)o.x, (int)o.y, 0, (int)o.w, (int)o.h, color);
        }
    }

    // --- Bottom screen: menu / status + touch buttons ---
    C2D_TargetClear(bottom, C2D_Color32f(0.1f, 0.1f, 0.18f, 1.0f));
    C2D_SceneBegin(bottom);

    if (touchBindings.empty()) {
        // Demo fallback touch button.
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

    // Status bar at the bottom of the lower screen.
    C2D_DrawRectSolid(0, bottomH - 20, 0, bottomW, 20, C2D_Color32f(0.2f, 0.2f, 0.3f, 1.0f));
}
