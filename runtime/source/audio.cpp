#include "audio.h"

#include <3ds.h>
#include <stdio.h>
#include <string.h>

namespace audio {

static const int CHANNELS = 8;
static ndspWaveBuf waves[CHANNELS]; // must outlive playback
static bool ready = false;

bool init() {
    if (!ready && R_SUCCEEDED(ndspInit())) {
        ndspSetOutputMode(NDSP_OUTPUT_STEREO);
        ready = true;
    }
    return ready;
}

static void release(int ch) {
    ndspChnReset(ch);
    if (waves[ch].data_vaddr) linearFree((void*)waves[ch].data_vaddr);
    memset(&waves[ch], 0, sizeof(waves[ch]));
}

void stopAll() {
    if (!ready) return;
    for (int i = 0; i < CHANNELS; i++) release(i);
}

void shutdown() {
    if (!ready) return;
    stopAll();
    ndspExit();
    ready = false;
}

bool playWav(const char* path, bool looping) {
    if (!init()) return false;
    FILE* f = fopen(path, "rb");
    if (!f) return false;

    char riff[12];
    u16 fmt[8] = {0};
    char id[4];
    u32 size = 0, len = 0;
    void* data = nullptr;
    if (fread(riff, 1, 12, f) == 12 && !memcmp(riff, "RIFF", 4) && !memcmp(riff + 8, "WAVE", 4)) {
        while (fread(id, 1, 4, f) == 4 && fread(&size, 1, 4, f) == 4) {
            long next = ftell(f) + size + (size & 1);
            if (!memcmp(id, "fmt ", 4) && size >= 16) {
                if (fread(fmt, 1, 16, f) != 16) break;
            } else if (!memcmp(id, "data", 4)) {
                if (size <= 4 * 1024 * 1024) data = linearAlloc(size);
                if (data) len = fread(data, 1, size, f);
                break;
            }
            fseek(f, next, SEEK_SET);
        }
    }
    fclose(f);

    // fmt: [0] format, [1] channels, [2..3] rate, [7] bits
    if (!len || fmt[0] != 1 || fmt[7] != 16 || fmt[1] < 1 || fmt[1] > 2) {
        if (data) linearFree(data);
        return false;
    }

    int ch = 0;
    for (int i = 0; i < CHANNELS; i++) {
        if (waves[i].status == NDSP_WBUF_FREE || waves[i].status == NDSP_WBUF_DONE) { ch = i; break; }
    }
    release(ch);
    ndspChnSetFormat(ch, fmt[1] == 2 ? NDSP_FORMAT_STEREO_PCM16 : NDSP_FORMAT_MONO_PCM16);
    ndspChnSetRate(ch, (float)(fmt[2] | ((u32)fmt[3] << 16)));
    waves[ch].data_vaddr = data;
    waves[ch].nsamples = len / (2 * fmt[1]);
    waves[ch].looping = looping;
    DSP_FlushDataCache(data, len);
    ndspChnWaveBufAdd(ch, &waves[ch]);
    return true;
}

} // namespace audio
