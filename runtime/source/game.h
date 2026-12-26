#pragma once

#include <3ds.h>
#include <citro2d.h>
#include <map>
#include <string>
#include <vector>

struct RuntimeObject {
    std::string id;
    std::string type;
    float x = 0, y = 0, w = 24, h = 24;
    int layer = 0;
};

struct Enemy {
    std::string id;
    float x = 0, y = 0, w = 24, h = 24;
    float startX = 0, dir = 1;
};

struct TouchBinding {
    std::string id;
    std::string action;
    int x = 0, y = 0, w = 0, h = 0;
};

struct Collectible {
    std::string id;
    float x = 0, y = 0, w = 16, h = 16;
    bool collected = false;
};

struct RuleAction {
    std::string type;
    std::string params; // raw JSON, interpreted per action type
};

struct Rule {
    std::string id;
    std::string event;
    std::string target; // empty = any target
    std::vector<RuleAction> actions;
};

struct Player {
    float x = 50, y = 180;
    float vx = 0, vy = 0;
    float w = 24, h = 24;
    bool onGround = false;
    bool won = false;
    int collected = 0;
};

// Physics tuning (pixels per frame at 60 FPS).
static const float MOVE_SPEED = 2.2f;
static const float GRAVITY = 0.45f;
static const float JUMP_VELOCITY = 8.2f;
static const float MAX_FALL = 12.0f;

// The game runtime. Owns both screen render targets, the exported project
// data, the player, and the game state.
// Top screen: main game world. Bottom screen: menu / status / touch buttons.
class Game {
public:
    void init();
    void shutdown();

    // Load exported runtime data (line-based format produced by the editor).
    // Returns false if the file cannot be read (demo fallback is used).
    bool loadData(const char* path);

    // Load exported event rules (line-based rules file). Returns false if the
    // file cannot be read (no rules active).
    bool loadRules(const char* path);

    // Fire all rules matching `event` (and `target` when set).
    void fireEvent(const std::string& event, const std::string& target);

    // Called once per frame.
    //  - keysHeld: currently held buttons (hidKeysHeld)
    //  - circleDX: circle pad X (-255..255)
    //  - touched/touchX/touchY: touchscreen press on this frame
    void update(u32 keysHeld, int circleDX, bool touched, int touchX, int touchY);

    // Draws one frame to both screens. Call between C3D_FrameBegin/End.
    void render();

    void togglePause() { paused = !paused; menuOpen = false; }
    bool isPaused() const { return paused; }
    bool hasData() const { return loaded; }

private:
    C3D_RenderTarget* top = nullptr;
    C3D_RenderTarget* bottom = nullptr;
    bool paused = false;
    bool loaded = false;
    int toggleCount = 0;

    Player player;
    std::vector<RuntimeObject> platforms;
    std::vector<Collectible> collectibles;
    std::vector<RuntimeObject> goals;
    std::vector<RuntimeObject> decor;
    std::vector<Enemy> enemies;
    std::map<std::string, std::string> spriteKeys; // object id -> sprite
    std::string playerId;
    float spawnX = 50, spawnY = 180;

    void updateEnemies();
    void restart();
    void label(const std::string& text, float centerX, float y, float scale);
    bool menuOpen = false;
    std::string dataPath;
    C2D_TextBuf textBuf = nullptr;
    void drawObject(const std::string& id, float x, float y, float w, float h, u32 color);
    std::vector<TouchBinding> touchBindings;
    std::vector<Rule> rules;
    std::map<std::string, int> variables;
    int topW = 400, topH = 240;
    int bottomW = 320, bottomH = 240;

    void executeAction(const RuleAction& action);
    void updatePlayer(u32 keysHeld, int circleDX);
    static bool overlaps(float ax, float ay, float aw, float ah,
                          float bx, float by, float bw, float bh);
};
