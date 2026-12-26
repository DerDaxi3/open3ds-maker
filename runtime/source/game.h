#pragma once

#include <3ds.h>
#include <citro2d.h>

// Touch button rectangle on the bottom screen: [x, y, w, h].
// Must match the touch region configured in the project (bottom.touch_regions).
static const int BTN_X = 10;
static const int BTN_Y = 10;
static const int BTN_W = 80;
static const int BTN_H = 40;

// The game runtime. Owns both screen render targets and the game state.
// Top screen: main game world. Bottom screen: menu / status / touch button.
class Game {
public:
    void init();
    void shutdown();

    // Called once per frame. `touched` is true on the frame the touchscreen
    // was pressed; touchX/touchY are bottom-screen pixel coordinates.
    void update(bool touched, int touchX, int touchY, u32 keysDown);

    // Draws one frame to both screens. Call between C3D_FrameBegin/End.
    void render();

    bool isPaused() const { return paused; }

private:
    C3D_RenderTarget* top = nullptr;
    C3D_RenderTarget* bottom = nullptr;
    bool paused = false;
    int toggleCount = 0;
};
