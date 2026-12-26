#!/bin/bash
# Open3DS Maker — macOS Setup & Start
# Doppelklicken zum Ausführen (oder im Terminal: bash install.command)

cd "$(dirname "$0")"

echo "======================================"
echo "  Open3DS Maker — macOS Setup"
echo "======================================"
echo ""

missing=0

# 1. Node.js (bringt npm mit)
if command -v node &> /dev/null; then
  echo "✓ Node.js $(node --version) installiert"
else
  echo "❌ Node.js fehlt"
  echo "   → Installiere den LTS macOS Installer von https://nodejs.org"
  open "https://nodejs.org" 2>/dev/null || true
  missing=1
fi

# 2. Rust (Backend der Desktop-App)
if command -v cargo &> /dev/null; then
  echo "✓ Rust $(rustc --version 2>/dev/null | cut -d' ' -f2) installiert"
else
  echo "❌ Rust fehlt"
  echo "   → Installiere mit diesem Befehl im Terminal:"
  echo "     curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  missing=1
fi

# 3. Xcode Command Line Tools (C-Compiler, needed by Rust)
if xcode-select -p &> /dev/null; then
  echo "✓ Xcode Command Line Tools installiert"
else
  echo "❌ Xcode Command Line Tools fehlen"
  echo "   → Installiere mit diesem Befehl im Terminal:"
  echo "     xcode-select --install"
  missing=1
fi

# 4. devkitPro (only needed for CIA/3DSX builds, not for the editor)
if [ -d "/opt/devkitpro" ]; then
  echo "✓ devkitPro installiert (für 3DS-Builds)"
else
  echo "⚠ devkitPro nicht installiert"
  echo "   → Nur nötig zum Bauen von CIA-Spielen, nicht zum Editor-benutzen."
  echo "     Anleitung: docs/getting-started.md"
fi

echo ""

if [ $missing -ne 0 ]; then
  echo "Bitte installiere die fehlenden Komponenten (❌ oben)"
  echo "und führe dieses Skript danach erneut aus."
  echo ""
  read -p "Terminal zum manuellen Eintippen offen lassen? (j/n) " answer
  if [ "$answer" = "j" ] || [ "$answer" = "J" ]; then
    exec bash
  fi
  exit 1
fi

echo ""
echo "Installiere npm Abhängigkeiten ..."
npm install

echo ""
echo "Starte Open3DS Maker ..."
echo "(Das kompiliert beim ersten Mal das Rust-Backend, das kann einen Moment dauern.)"
echo ""
npm run tauri dev
