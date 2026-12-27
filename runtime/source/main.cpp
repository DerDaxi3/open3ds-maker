#include <3ds.h>
#include <citro3d.h>
#include <citro2d.h>

#include "game.h"
#include "audio.h"

int main(int argc, char* argv[]) {
    (void)argc;
    (void)argv;

    gfxInitDefault();
    C3D_init(C3D_DEFAULT_CMDBUF_SIZE);
    C2D_init(C2D_DEFAULT_MAX_OBJECTS);
    audio::init();

    Game game;
    game.init();
    // Load exported project data. Falls back to the built-in demo scene if
    // the file is missing. Path is relative to the runtime working directory;
    // the build pipeline copies runtime-data/ into runtime/data/.
    game.loadData("data/project.o3dsdata");
    game.loadRules("data/rules.o3dsdata");
    game.fireEvent("level_start", "");

    while (aptMainLoop()) {
        gspWaitForVBlank();
        hidScanInput();

        u32 keysDown = hidKeysDown();
        u32 keysHeld = hidKeysHeld();
        u32 both = KEY_START | KEY_SELECT;
        if ((keysHeld & both) == both) break;
        if (keysDown & KEY_START) game.togglePause();
        circlePosition circle;
        hidCirclePadRead(&circle);

        bool touched = false;
        int touchX = 0;
        int touchY = 0;
        if (keysDown & KEY_TOUCH) {
            touchPosition touch;
            hidTouchRead(&touch);
            touched = true;
            touchX = touch.px;
            touchY = touch.py;
        }

        game.update(keysHeld, circle.dx, touched, touchX, touchY);

        C3D_FrameBegin(C3D_FRAME_SYNCDRAW);
        game.render();
        C3D_FrameEnd(0);
    }

    game.shutdown();
    audio::shutdown();
    C2D_fini();
    C3D_fini();
    gfxExit();
    return 0;
}
