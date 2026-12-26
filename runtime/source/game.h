#pragma once

#include <3ds.h>
#include <citro2d.h>
#include <string>
#include <vector>

struct RuntimeObject {
    std::string id;
    std::string type;
    float x = 0, y = 0, w = 24, h = 24;
    int layer = 0;
};

struct TouchBinding {
    std::string id;
    std::string action;
    int x = 0, y = 0, w = 0, h = 0;
};

// The game runtime. Owns both screen render targets, the exported project
// data, and the game state.
// Top screen: main game world. Bottom screen: menu / status / touch buttons.
class Game {
public:
    void init();
    void shutdown();

    // Load exported runtime data (line-based format produced by the editor).
    // Returns false if the file cannot be read (demo fallback is used).
    bool loadData(const char* path);

    // Called once per frame. `touched` is true on the frame the touchscreen
    // was pressed; touchX/touchY are bottom-screen pixel coordinates.
    void update(bool touched, int touchX, int touchY, u32 keysDown);

    // Draws one frame to both screens. Call between C3D_FrameBegin/End.
    void render();

    bool isPaused() const { return paused; }
    bool hasData() const { return !objects.empty(); }

private:
    C3D_RenderTarget* top = nullptr;
    C3D_RenderTarget* bottom = nullptr;
    bool paused = false;
    int toggleCount = 0;

    std::vector<RuntimeObject> objects;
    std::vector<TouchBinding> touchBindings;
    int topW = 400, topH = 240;
    int bottomW = 320, bottomH = 240;
    std::string topContent = "game_world";
    std::string bottomContent = "status_menu";
};
