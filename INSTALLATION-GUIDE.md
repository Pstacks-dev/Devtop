# DevTop installation guide

## Windows 10/11 (x64)
1. Download `DevTop-Setup.exe`.
2. Run it and follow the Windows setup wizard.
3. Keep the default install location unless you need a custom one.
4. Enable PATH integration if the installer offers it, then finish.
5. Open a new PowerShell or Command Prompt window and run `devtop`.
Uninstall from **Settings → Apps → Installed apps → DevTop → Uninstall**.

## macOS (Intel and Apple Silicon)
1. Download and open `DevTop-macos-universal.dmg`.
2. Double-click `DevTop-Installer.pkg`.
3. Follow the macOS Installer wizard.
4. Open Terminal and run `devtop`.
Uninstall with `sudo rm /usr/local/bin/devtop`.

## Linux (x86_64)
1. Download `DevTop-linux-x86_64.AppImage`.
2. Allow it to run as a program in file Properties, or run `chmod +x DevTop-linux-x86_64.AppImage`.
3. Double-click it, or run `./DevTop-linux-x86_64.AppImage` in a terminal.
To uninstall, delete the AppImage file.

## Notes
- Linux currently targets x86_64, not ARM64.
- macOS includes a universal Intel + Apple Silicon executable.
- Builds are currently unsigned, so Windows/macOS may show security warnings. Download only from the official DevTop repository.
- Open a new terminal after Windows installation before testing PATH.