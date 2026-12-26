# Getting Started with Open3DS Maker

## Prerequisites

### For the Desktop App (Editor)

- **macOS 12+**, **Windows 10+**, or **Linux** (x86_64)
- No dedicated GPU required

### For Building 3DS Homebrew (CIA / .3dsx)

You need [devkitPro](https://devkitpro.org/wiki/Getting_Started) installed:

**macOS:**
```bash
# Download and run the devkitPro pacman installer (.pkg), then:
sudo dkp-pacman -S 3ds-dev
```

**Linux (Debian/Ubuntu):**
```bash
wget -U "dkp-apt" https://apt.devkitpro.org/install-devkitpro-pacman
chmod +x ./install-devkitpro-pacman
sudo ./install-devkitpro-pacman
sudo dkp-pacman -S 3ds-dev
```

**Windows:** Use the devkitPro graphical installer, or WSL with the Linux instructions.

After installation, ensure these environment variables are set:
```bash
export DEVKITPRO=/opt/devkitpro
export DEVKITARM=$DEVKITPRO/devkitARM
export PATH=$DEVKITARM/bin:$DEVKITPRO/tools/bin:$PATH
```

## Your First Project

1. Open Open3DS Maker
2. Click **New Project** and enter a project name
3. The editor generates a unique title ID automatically
4. Import a PNG sprite for your player character
5. Place platforms, collectibles, and a goal in the scene
6. Configure what appears on the top and bottom screens
7. Click **Build CIA** to produce an installable `.cia` file

The CIA file is saved to your project's `build/` folder. Transfer it to your 3DS SD card and install it with a title manager such as FBI (on a homebrew-enabled console).

## Important Notes

- **CIA vs .3dsx**: CIA is the primary output (installable to the home menu). .3dsx is for testing via the Homebrew Launcher.
- **Both screens required**: Every project must configure the top screen, bottom screen, and touch input. The build will fail without valid screen assignments.
- **No cloud needed**: Everything runs locally. The optional AI assistant (LM Studio) is never required.
- **Installation is manual**: Open3DS Maker never installs anything on your 3DS automatically. You transfer the CIA yourself.
