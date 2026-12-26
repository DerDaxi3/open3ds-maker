#pragma once

#include <3ds.h>

// Minimal audio system for the runtime, built on libctru ndsp.
// Supports looping background music and one-shot sound effects from WAV
// files (PCM 16-bit). NOT yet compiled/tested (no devkitPro in sandbox).

namespace audio {

// Initialize ndsp and reserve channels. Call once at startup.
bool init();
void shutdown();

// Play a WAV file. If looping, restarts and loops; otherwise one-shot.
// Returns false if the file cannot be loaded or is not supported PCM WAV.
bool playWav(const char* path, bool looping);
void stopAll();

} // namespace audio
