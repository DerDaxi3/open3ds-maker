// Minimal audio system for the Open3DS Maker runtime (libctru ndsp).
// NOT yet compiled/tested (no devkitPro in sandbox).

#include "audio.h"

#include <string.h>
#include <stdio.h>

namespace audio {

static const int MAX_CHN = 8;
static bool initialized = false;

// Simple WAV (PCM 16-bit) reader: extracts the data chunk.
// Returns false if not a supported PCM WAV.
static bool loadWavPcm(const char* path, void** outData, u32* outSize, u16* outChannels, u32* outSampleRate) {
    FILE* f = fopen(path, "rb");
    if (!f) return false;
    fseek(f, 0, SEEK_END);
    long size = ftell(f);
    fseek(f, 0, SEEK_SET);
    if (size < 44) { fclose(f); return false; }

    unsigned char* buf = (unsigned char*)linearAlloc(size);
    if (!buf) { fclose(f); return false; }
    if (fread(buf, 1, size, f) != (size_t)size) { linearFree(buf); fclose(f); return false; }
    fclose(f);

    if (memcmp(buf, "RIFF", 4) != 0 || memcmp(buf + 8, "WAVE", 4) != 0) {
        linearFree(buf);
        return false;
    }

    // Walk chunks to find fmt and data.
    u16 channels = 0;
    u32 sampleRate = 0;
    u16 bits = 0;
    u32 dataOffset = 0;
    u32 dataSize = 0;
    long pos = 12;
    while (pos + 8 <= size) {
        u32 chunkSize = buf[pos + 4] | (buf[pos + 5] << 8) | (buf[pos + 6] << 16) | ((u32)buf[pos + 7] << 24);
        if (memcmp(buf + pos, "fmt ", 4) == 0 && chunkSize >= 16) {
            channels = buf[pos + 10] | (buf[pos + 11] << 8);
            sampleRate = buf[pos + 12] | (buf[pos + 13] << 8) | (buf[pos + 14] << 16) | ((u32)buf[pos + 15] << 24);
            bits = buf[pos + 22] | (buf[pos + 23] << 8);
        } else if (memcmp(buf + pos, "data", 4) == 0) {
            dataOffset = pos + 8;
            dataSize = chunkSize;
            if (dataOffset + dataSize > (u32)size) dataSize = size - dataOffset;
        }
        pos += 8 + chunkSize + (chunkSize & 1);
    }

    if (!dataOffset || bits != 16 || (channels != 1 && channels != 2)) {
        linearFree(buf);
        return false;
    }

    *outData = buf;
    *outSize = dataSize;
    *outChannels = channels;
    *outSampleRate = sampleRate;
    return true;
}

bool init() {
    if (initialized) return true;
    if (R_SUCCEEDED(ndspInit())) {
        ndspSetOutputMode(NDSP_OUTPUT_STEREO);
        ndspSetOutputCount(1);
        initialized = true;
        return true;
    }
    return false;
}

void shutdown() {
    if (!initialized) return;
    for (int i = 0; i < MAX_CHN; i++) ndspChnReset(i);
    ndspExit();
    initialized = false;
}

bool playWav(const char* path, bool looping) {
    if (!initialized && !init()) return false;

    void* data = nullptr;
    u32 size = 0;
    u16 channels = 0;
    u32 sampleRate = 0;
    if (!loadWavPcm(path, &data, &size, &channels, &sampleRate)) return false;

    // Find a free channel.
    int ch = -1;
    for (int i = 0; i < MAX_CHN; i++) {
        if (!ndspChnIsPlaying(i)) { ch = i; break; }
    }
    if (ch < 0) ch = 0; // steal channel 0

    ndspChnReset(ch);
    ndspChnSetInterp(ch, NDSP_INTERP_LINEAR);
    ndspChnSetRate(ch, (float)sampleRate);

    ndspWaveBuf wave = {0};
    wave.data_vaddr = data;
    wave.nsamples = size / (channels * 2); // 16-bit samples
    wave.offset = 0;
    wave.status = NDSP_WBUF_FREE;
    wave.looping = looping;
    ndspChnWaveBufAdd(ch, &wave);
    ndspChnPlay(ch);
    return true;
}

void stopAll() {
    for (int i = 0; i < MAX_CHN; i++) ndspChnReset(i);
}

} // namespace audio
