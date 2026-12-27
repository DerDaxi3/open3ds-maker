// Open3DS Maker — 3D Proof-of-Concept (citro3d).
// Renders a rotating untextured cube on the top screen.
// Based on the devkitPro 3ds-examples textured_cube structure, simplified.
//
// STATUS: API follows the official example. NOT compiled/tested here.
// Shader binaries must be generated with picasso + bin2s (see README.md).

#include <3ds.h>
#include <citro3d.h>
#include <string.h>
#include <math.h>

// Generated at build time by picasso + bin2s from shader/v.glsl and shader/d.glsl.
#include "shader_bin.h"

#define CLEAR_COLOR 0x102030FF
#define DISPLAY_TRANSFER_FLAGS \
    (GX_TRANSFER_FLIP_VERT(0) | GX_TRANSFER_OUT_TILED(0) | GX_TRANSFER_RAW_COPY(0) | \
     GX_TRANSFER_IN_FORMAT(GX_TRANSFER_FMT_RGBA8) | GX_TRANSFER_OUT_FORMAT(GX_TRANSFER_FMT_RGB8) | \
     GX_TRANSFER_SCALING(GX_TRANSFER_SCALE_NO))

typedef struct { float position[3]; } vertex;

// Cube, 36 vertices (12 triangles), non-indexed.
static const vertex cube[] = {
    // front (z=+0.5)
    { {-0.5f,-0.5f, 0.5f} }, { { 0.5f,-0.5f, 0.5f} }, { { 0.5f, 0.5f, 0.5f} },
    { { 0.5f, 0.5f, 0.5f} }, { {-0.5f, 0.5f, 0.5f} }, { {-0.5f,-0.5f, 0.5f} },
    // back (z=-0.5)
    { { 0.5f,-0.5f,-0.5f} }, { {-0.5f,-0.5f,-0.5f} }, { {-0.5f, 0.5f,-0.5f} },
    { {-0.5f, 0.5f,-0.5f} }, { { 0.5f, 0.5f,-0.5f} }, { { 0.5f,-0.5f,-0.5f} },
    // left (x=-0.5)
    { {-0.5f,-0.5f,-0.5f} }, { {-0.5f,-0.5f, 0.5f} }, { {-0.5f, 0.5f, 0.5f} },
    { {-0.5f, 0.5f, 0.5f} }, { {-0.5f, 0.5f,-0.5f} }, { {-0.5f,-0.5f,-0.5f} },
    // right (x=+0.5)
    { { 0.5f,-0.5f, 0.5f} }, { { 0.5f,-0.5f,-0.5f} }, { { 0.5f, 0.5f,-0.5f} },
    { { 0.5f, 0.5f,-0.5f} }, { { 0.5f, 0.5f, 0.5f} }, { { 0.5f,-0.5f, 0.5f} },
    // top (y=+0.5)
    { {-0.5f, 0.5f, 0.5f} }, { { 0.5f, 0.5f, 0.5f} }, { { 0.5f, 0.5f,-0.5f} },
    { { 0.5f, 0.5f,-0.5f} }, { {-0.5f, 0.5f,-0.5f} }, { {-0.5f, 0.5f, 0.5f} },
    // bottom (y=-0.5)
    { {-0.5f,-0.5f,-0.5f} }, { { 0.5f,-0.5f,-0.5f} }, { { 0.5f,-0.5f, 0.5f} },
    { { 0.5f,-0.5f, 0.5f} }, { {-0.5f,-0.5f, 0.5f} }, { {-0.5f,-0.5f,-0.5f} },
};
#define cube_count (sizeof(cube) / sizeof(cube[0]))

static DVLB_s* vshader_dvlb;
static DVLB_s* dshader_dvlb;
static shaderProgram_s program;
static int uLoc_projection, uLoc_modelView;
static C3D_Mtx projection;
static void* vbo_data;
static float angle = 0.0f;

static void sceneInit(void) {
    vshader_dvlb = DVLB_ParseFile((u32*)vshader_shbin, vshader_shbin_size);
    dshader_dvlb = DVLB_ParseFile((u32*)dshader_shbin, dshader_shbin_size);
    shaderProgramInit(&program);
    shaderProgramSetVsh(&program, &vshader_dvlb->DVLE[0]);
    shaderProgramSetPsh(&program, &dshader_dvlb->DVLE[0]);
    C3D_BindProgram(&program);

    uLoc_projection = shaderInstanceGetUniformLocation(program.vertexShader, "projection");
    uLoc_modelView  = shaderInstanceGetUniformLocation(program.vertexShader, "modelView");

    C3D_AttrInfo* attrInfo = C3D_GetAttrInfo();
    AttrInfo_Init(attrInfo);
    AttrInfo_AddLoader(attrInfo, 0, GPU_FLOAT, 3); // position

    Mtx_PerspTilt(&projection, C3D_AngleFromDegrees(80.0f), C3D_AspectRatioTop,
                  0.01f, 1000.0f, false);

    vbo_data = linearAlloc(sizeof(cube));
    memcpy(vbo_data, cube, sizeof(cube));

    C3D_BufInfo* bufInfo = C3D_GetBufInfo();
    BufInfo_Init(bufInfo);
    BufInfo_Add(bufInfo, vbo_data, sizeof(vertex), 1, 0x210);
}

static void sceneRender(void) {
    C3D_Mtx modelView;
    Mtx_Identity(&modelView);
    Mtx_Translate(&modelView, 0.0, 0.0, -2.0, true);
    Mtx_RotateY(&modelView, angle, true);
    Mtx_RotateX(&modelView, angle * 0.7f, true);
    angle += (float)M_PI / 180.0f;

    C3D_FVUnifMtx4x4(GPU_VERTEX_SHADER, uLoc_projection, &projection);
    C3D_FVUnifMtx4x4(GPU_VERTEX_SHADER, uLoc_modelView, &modelView);

    C3D_DrawArrays(GPU_TRIANGLES, 0, cube_count);
}

int main(void) {
    gfxInitDefault();
    C3D_Init(C3D_DEFAULT_CMDBUF_SIZE);

    C3D_RenderTarget* target = C3D_RenderTargetCreate(240, 400, GPU_RB_RGBA8, GPU_RB_DEPTH24_STENCIL8);
    C3D_RenderTargetSetOutput(target, GFX_TOP, GFX_LEFT, DISPLAY_TRANSFER_FLAGS);

    sceneInit();

    while (aptMainLoop()) {
        hidScanInput();
        if (hidKeysDown() & (KEY_START | KEY_SELECT)) break;

        C3D_FrameBegin(C3D_FRAME_SYNCDRAW);
        C3D_RenderTargetClear(target, C3D_CLEAR_ALL, CLEAR_COLOR, 0);
        C3D_FrameDrawOn(target);
        sceneRender();
        C3D_FrameEnd(0);
    }

    linearFree(vbo_data);
    shaderProgramFree(&program);
    DVLB_Free(vshader_dvlb);
    DVLB_Free(dshader_dvlb);
    C3D_Fini();
    gfxExit();
    return 0;
}
