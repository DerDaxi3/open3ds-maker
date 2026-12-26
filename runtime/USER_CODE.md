# User C/C++ Code in der Runtime

Du kannst eigene C- oder C++-Dateien zu einem Open3DS-Maker-Projekt
hinzufügen (Editor → „C/C++-Dateien"). Beim Build werden sie in den
Runtime-`source/`-Ordner kopiert und mitkompiliert.

## Hooks

Die Runtime ruft zwei optionale Hooks auf. Definiere sie in deinen
Dateien (als `extern "C"` bei C++):

- **`user_init()`** — wird einmal beim Start aufgerufen (nach dem Laden der
  Spieldaten).
- **`user_update()`** — wird jeden Frame aufgerufen (nach der Basis-Spiellogik).

Beide sind optionale Weak-Symbole: Wenn du sie nicht definierst, linkt die
Runtime trotzdem.

## Beispiel (`src/my_code.c` im Projekt)

```c
#include <3ds.h>

static int counter = 0;

void user_init(void) {
    counter = 0;
    // Eigene Initialisierung hier …
}

void user_update(void) {
    counter++;
    // Eigene Spiellogik pro Frame hier …
    // Hinweis: Keine eigene main()-Funktion definieren!
}
```

## Hinweise

- Definiere **keine** eigene `main()`-Funktion — die Runtime stellt sie.
- Die Runtime stellt Spieler-Position, Plattform-Kollisionen usw. intern
  bereit; für eigenen Zugriff auf den Spielstand sind weitere APIs geplant.
- C++-Dateien: Hooks mit `extern "C"` deklarieren.
