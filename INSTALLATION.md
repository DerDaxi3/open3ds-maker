# Installation (Mac mit Apple Silicon)

1. Auf GitHub unter **Actions** den neuesten grünen Lauf öffnen und **Open3DS-Maker-Mac** laden.
2. ZIP und `.dmg` öffnen, die App in **Programme** ziehen.
3. Die App ist nicht von Apple beglaubigt. Blockiert macOS den ersten Start:
   Systemeinstellungen → Datenschutz & Sicherheit → **Dennoch öffnen**.

devkitPro, Node.js, Rust und Xcode sind zum Spielebauen nicht nötig.

# Erstes Spiel

1. Projektname (kleine Buchstaben und Bindestriche), Anzeigename und Autor eintragen.
2. **Ordner wählen**, dann **Projekt erstellen**. Das Projekt öffnet sich mit fertigem Boden.
3. Unter Sprite-Import **PNG wählen** (höchstens 256×256), einen Namen vergeben, importieren.
4. Im Editor Objekte hinzufügen: `platform`, `collectible`, `enemy_spawn`, `goal`.
   Bei einem Objekt lässt sich unter **Sprite** das Bild auswählen. Danach **Speichern**.
5. Zurück auf **Projekte**, unter **Build & Toolchain** auf **CIA bauen**.

Steuerung: Circle Pad oder Steuerkreuz laufen, A oder B springen, Start pausiert,
Start + Select beendet.
