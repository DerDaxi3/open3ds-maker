#include "game.h"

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

void Game::update(bool touched, int touchX, int touchY, u32 keysDown) {
    (void)keysDown;
    if (!touched) return;

    // Bottom-screen touch button -> toggle pause (the defined game action).
    if (touchX >= BTN_X && touchX <= BTN_X + BTN_W &&
        touchY >= BTN_Y && touchY <= BTN_Y + BTN_H) {
        paused = !paused;
        toggleCount++;
    }
}

void Game::render() {
    // --- Top screen: main game world ---
    C2D_TargetClear(top, C2D_Color32f(0.05f, 0.08f, 0.15f, 1.0f));
    C2D_SceneBegin(top);
    // Placeholder world: a "ground" platform and the player marker.
    C2D_DrawRectSolid(0, 200, 0, 400, 40, C2D_Color32f(0.55f, 0.6f, 0.68f, 1.0f));
    u32 playerColor = paused ? C2D_Color32f(0.5f, 0.5f, 0.5f, 1.0f)
                             : C2D_Color32f(0.3f, 0.79f, 0.94f, 1.0f);
    C2D_DrawRectSolid(50, 180, 0, 24, 24, playerColor);

    // --- Bottom screen: menu / status + touch button ---
    C2D_TargetClear(bottom, C2D_Color32f(0.1f, 0.1f, 0.18f, 1.0f));
    C2D_SceneBegin(bottom);
    u32 btnColor = paused ? C2D_Color32f(1.0f, 0.82f, 0.4f, 1.0f)
                          : C2D_Color32f(0.97f, 0.15f, 0.52f, 1.0f);
    C2D_DrawRectSolid(BTN_X, BTN_Y, 0, BTN_W, BTN_H, btnColor);
    // Status bar at the bottom of the lower screen.
    C2D_DrawRectSolid(0, 220, 0, 320, 20, C2D_Color32f(0.2f, 0.2f, 0.3f, 1.0f));
}
