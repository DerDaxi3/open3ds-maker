import pathlib

def sub(f, old, new):
    p = pathlib.Path(f); s = p.read_text(); assert old in s, (f, old)
    p.write_text(s.replace(old, new, 1))

h = 'runtime/source/game.h'
sub(h, 'void togglePause() { paused = !paused; }', 'void togglePause() { paused = !paused; menuOpen = false; }')
sub(h, '    void updateEnemies();\n', '''    void updateEnemies();
    void restart();
    void label(const std::string& text, float centerX, float y, float scale);
    bool menuOpen = false;
    std::string dataPath;
    C2D_TextBuf textBuf = nullptr;
''')

g = 'runtime/source/game.cpp'
sub(g, '    C2D_Prepare();\n', '    C2D_Prepare();\n    textBuf = C2D_TextBufNew(512);\n')
sub(g, '    sprites::freeAll();\n', '    sprites::freeAll();\n    if (textBuf) C2D_TextBufDelete(textBuf);\n    textBuf = nullptr;\n')
sub(g, '    loaded = true;\n', '    dataPath = path;\n    loaded = true;\n')

s = pathlib.Path(g).read_text()
i = s.index('    if (!touched) return;')
j = s.index('static u32 colorForType')
s = s[:i] + '''    if (!touched) return;
    bool restartShown = menuOpen || player.won;
    if (restartShown && touchX >= 90 && touchX <= 230 && touchY >= 110 && touchY <= 160) {
        restart();
        return;
    }
    for (const auto& t : touchBindings) {
        if (touchX >= t.x && touchX <= t.x + t.w && touchY >= t.y && touchY <= t.y + t.h) {
            if (t.action == "pause") {
                togglePause();
                toggleCount++;
            } else if (t.action == "toggle_menu") {
                menuOpen = !menuOpen;
                paused = menuOpen;
            }
        }
    }
}

// Level neu laden: Figur, Münzen und Gegner stehen wieder am Anfang.
void Game::restart() {
    player = Player();
    variables.clear();
    paused = false;
    menuOpen = false;
    const std::string path = dataPath;
    if (!path.empty()) loadData(path.c_str());
}

void Game::label(const std::string& text, float centerX, float y, float scale) {
    C2D_Text t;
    C2D_TextParse(&t, textBuf, text.c_str());
    C2D_TextOptimize(&t);
    C2D_DrawText(&t, C2D_WithColor | C2D_AlignCenter, centerX, y, 0.5f, scale, scale,
                 C2D_Color32f(1.0f, 1.0f, 1.0f, 1.0f));
}

''' + s[j:]

def rep(old, new):
    global s
    assert old in s, old
    s = s.replace(old, new, 1)

rep('void Game::render() {\n', 'void Game::render() {\n    C2D_TextBufClear(textBuf);\n')
rep('            C2D_DrawRectSolid(0, 0, 0, topW, topH, C2D_Color32f(0.02f, 0.5f, 0.3f, 0.35f));\n', '            C2D_DrawRectSolid(0, 0, 0, topW, topH, C2D_Color32f(0.02f, 0.5f, 0.3f, 0.35f));\n            label("Geschafft!", topW / 2, 90, 1.2f);\n')
rep('color = C2D_Color32f(1.0f, 0.82f, 0.4f, 1.0f);\n            }\n            C2D_DrawRectSolid(t.x, t.y, 0, t.w, t.h, color);', '''color = C2D_Color32f(0.75f, 0.52f, 0.05f, 1.0f);
            }
            C2D_DrawRectSolid(t.x, t.y, 0, t.w, t.h, color);
            std::string name = t.action == "pause" ? (paused ? "Weiter" : "Pause")
                             : t.action == "toggle_menu" ? "Menü" : t.action;
            label(name, t.x + t.w / 2, t.y + t.h / 2 - 9, 0.6f);''')
i = s.index('    int segs = player.collected')
k = s.rindex('}')
s = s[:i] + '''    label("Gesammelt: " + std::to_string(player.collected), bottomW / 2, bottomH - 19, 0.55f);

    if (menuOpen || player.won) {
        C2D_DrawRectSolid(90, 110, 0, 140, 50, C2D_Color32f(0.02f, 0.5f, 0.3f, 1.0f));
        label("Neu starten", 160, 125, 0.7f);
    }
''' + s[k:]
pathlib.Path(g).write_text(s)
