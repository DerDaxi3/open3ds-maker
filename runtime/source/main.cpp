#include <3ds.h>
#include <citro3d.h>
#include <citro2d.h>

#include "game.h"

int main(int argc, char* argv[]) {
    (void)argc;
    (void)argv;

    gfxInitDefault();
    C3D_init(C3D_DEFAULT_CMDBUF_SIZE);
    C2D_init(C2D_DEFAULT_MAX_OBJECTS);

    Game game;
    game.init();

    while (aptMainLoop()) {
        gspWaitForVBlank();
        hidScanInput();

        u32 keysDown = hidKeysDown();
        // Start or Select exits the runtime.
        if (keysDown & (KEY_START | KEY_SELECT)) break;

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

        game.update(touched, touchX, touchY, keysDown);

        C3D_FrameBegin(C3D_FRAME_SYNCDRAW);
        game.render();
        C3D_FrameEnd(0);
    }

    game.shutdown();
    C2D_fini();
    C3D_fini();
    gfxExit();
    return 0;
}
