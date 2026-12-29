"""Package a native release build. Run on the target operating system."""
from pathlib import Path
import os
import platform
import shutil
import subprocess
import sys
import tarfile
import zipfile

root = Path(__file__).resolve().parents[1]
os.chdir(root)
subprocess.run(["cargo", "build", "--release", "--locked", "--bin", "mycelium-treaty"], check=True)
system = platform.system()
arch = platform.machine().lower()
name = f"mycelium-treaty-{system.lower()}-{arch}"
out = root / "dist"
out.mkdir(exist_ok=True)
folder = out / name
if folder.exists():
    shutil.rmtree(folder)
folder.mkdir()
binary = root / "target" / "release" / ("mycelium-treaty.exe" if system == "Windows" else "mycelium-treaty")
if system == "Darwin":
    app = folder / "Mycelium Treaty.app" / "Contents"
    (app / "MacOS").mkdir(parents=True)
    (app / "Resources").mkdir()
    shutil.copy2(binary, app / "MacOS" / "game")
    shutil.copytree(root / "assets", app / "Resources" / "assets")
    launcher = app / "MacOS" / "launch"
    launcher.write_text('#!/bin/sh\ncd "$(dirname "$0")/../Resources"\nexport BEVY_ASSET_ROOT="$PWD"\nexec ../MacOS/game\n')
    launcher.chmod(0o755)
    shutil.copy2(root / "assets/branding/icon.icns", app / "Resources" / "icon.icns")
    (app / "Info.plist").write_text('''<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict><key>CFBundleName</key><string>Mycelium Treaty</string>
<key>CFBundleIdentifier</key><string>org.mycelium-treaty.desktop</string>
<key>CFBundleIconFile</key><string>icon.icns</string><key>CFBundleExecutable</key><string>launch</string><key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string></dict></plist>''')
else:
    shutil.copy2(binary, folder / binary.name)
    shutil.copytree(root / "assets", folder / "assets")
    if system == "Linux":
        (folder / "mycelium-treaty.desktop").write_text(
            "[Desktop Entry]\nType=Application\nName=Mycelium Treaty\n"
            "Exec=mycelium-treaty\nIcon=mycelium-treaty\nCategories=Game;StrategyGame;\n")
subprocess.run(
    [sys.executable, str(root / "scripts" / "third_party_notices.py"), str(folder / "THIRD_PARTY_NOTICES.txt")],
    check=True,
)
if system == "Darwin":
    shutil.copy2(folder / "THIRD_PARTY_NOTICES.txt", app / "Resources" / "THIRD_PARTY_NOTICES.txt")
    shutil.copy2(root / "LICENSE", app / "Resources" / "LICENSE")
shutil.copy2(root / "LICENSE", folder / "LICENSE")
shutil.copy2(root / "docs" / "controls.md", folder / "CONTROLS.md")
if system == "Windows":
    with zipfile.ZipFile(out / (name + ".zip"), "w", zipfile.ZIP_DEFLATED) as archive:
        for path in folder.rglob("*"):
            if path.is_file():
                archive.write(path, path.relative_to(out))
else:
    with tarfile.open(out / (name + ".tar.gz"), "w:gz") as archive:
        archive.add(folder, arcname=name)
print(folder)
