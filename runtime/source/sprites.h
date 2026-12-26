#pragma once
#include <string>

namespace sprites {
// Zeichnet romfs:/sprite_<key>.bin an x/y, gestreckt auf w x h.
// false, wenn die Datei fehlt oder ungültig ist.
bool draw(const std::string& key, float x, float y, float w, float h);
void freeAll();
}
