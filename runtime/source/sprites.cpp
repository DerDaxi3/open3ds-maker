#include "sprites.h"

#include <citro2d.h>
#include <map>
#include <stdio.h>

namespace sprites {

struct Sprite {
    C3D_Tex tex;
    Tex3DS_SubTexture sub;
    bool ok = false;
};

static std::map<std::string, Sprite> cache;

static bool validSize(u16 v) { return v >= 8 && v <= 256 && !(v & (v - 1)); }

static void load(const std::string& key, Sprite& s) {
    FILE* f = fopen(("romfs:/sprite_" + key + ".bin").c_str(), "rb");
    if (!f) return;
    u16 head[4]; // width, height, texture width, texture height
    if (fread(head, 2, 4, f) == 4 && validSize(head[2]) && validSize(head[3]) &&
        C3D_TexInit(&s.tex, head[2], head[3], GPU_RGBA8)) {
        if (fread(s.tex.data, 1, s.tex.size, f) == s.tex.size) {
            C3D_TexFlush(&s.tex);
            C3D_TexSetFilter(&s.tex, GPU_NEAREST, GPU_NEAREST);
            s.sub = {head[0], head[1], 0.0f, 1.0f,
                     (float)head[0] / head[2], 1.0f - (float)head[1] / head[3]};
            s.ok = true;
        } else {
            C3D_TexDelete(&s.tex);
        }
    }
    fclose(f);
}

bool draw(const std::string& key, float x, float y, float w, float h) {
    auto it = cache.find(key);
    if (it == cache.end()) {
        it = cache.emplace(key, Sprite()).first;
        load(key, it->second);
    }
    Sprite& s = it->second;
    if (!s.ok) return false;
    C2D_Image image = {&s.tex, &s.sub};
    C2D_DrawImageAt(image, x, y, 0.0f, nullptr, w / s.sub.width, h / s.sub.height);
    return true;
}

void freeAll() {
    for (auto& entry : cache) {
        if (entry.second.ok) C3D_TexDelete(&entry.second.tex);
    }
    cache.clear();
}

} // namespace sprites
