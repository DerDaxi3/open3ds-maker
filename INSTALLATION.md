# Installation (macOS, Apple Silicon)

Es gibt zwei Wege:

## Weg 1: Fertige App aus GitHub Actions (einfachste)

1. Gehe zu diesem Repository auf GitHub → Tab **Actions**.
2. Wähle den Workflow **„Build macOS App"** und starte ihn (manuell über
   **Run workflow**, oder er läuft automatisch bei Push).
3. Wenn der Lauf grün ist, lade das Artifact **open3ds-maker-mac** herunter.
4. Entpacke das Artifact und öffne die erzeugte **Open3DS Maker.app**.

Hinweis: Die App ist nicht von Apple notarisiert. Wenn macOS den ersten Start
blockiert: **Systemeinstellungen → Datenschutz & Sicherheit → „Dennoch öffnen"**.

Du brauchst für diesen Weg **keine** lokale Installation von Node.js, Rust oder
devkitPro.

## Weg 2: Aus dem Source bauen (für Entwicklung)

Voraussetzungen: Node.js, Rust und (für 3DS-Builds) devkitPro.

```bash
git clone https://github.com/DerDaxi3/open3ds-maker.git
cd open3ds-maker
git checkout vibe/mvp-setup-08488d
npm install
npm run tauri dev
```

Für das Bauen von CIA-Spielen werden zusätzlich devkitPro und die Paketierungs-
werkzeuge (makerom, bannertool) benötigt — siehe `docs/getting-started.md`.
