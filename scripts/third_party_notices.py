"""Collect dependency license notices for a native desktop distribution."""
import argparse
import json
from pathlib import Path
import subprocess


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    version = subprocess.check_output(["rustc", "-vV"], text=True)
    host = next(line.split(": ", 1)[1] for line in version.splitlines() if line.startswith("host: "))
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", host],
        text=True,
    ))
    reachable = {node["id"] for node in metadata["resolve"]["nodes"]}
    sections = ["Third-party dependency notices\n"]
    for package in sorted(metadata["packages"], key=lambda p: (p["name"], p["version"])):
        if not package["source"] or package["id"] not in reachable:
            continue
        directory = Path(package["manifest_path"]).parent
        files = sorted(
            path for path in directory.iterdir()
            if path.is_file() and path.name.lower().startswith(("license", "copying", "notice"))
        )
        if package["license_file"]:
            license_file = directory / package["license_file"]
            if license_file.is_file() and license_file not in files:
                files.append(license_file)
        sections.append(
            f"\n{'=' * 72}\n{package['name']} {package['version']}\n"
            f"License: {package['license'] or 'See package source'}\n"
            f"Authors: {', '.join(package['authors']) or 'See package source'}\n"
            f"Repository: {package['repository'] or 'See package source'}\n"
        )
        for path in files:
            sections.append(f"\n--- {path.name} ---\n{path.read_text(errors='replace')}\n")
    args.output.write_text("".join(sections), encoding="utf-8")


if __name__ == "__main__":
    main()
