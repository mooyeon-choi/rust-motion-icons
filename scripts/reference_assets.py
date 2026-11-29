"""Regenerate the checked-in reference SVGs and single-file catalog with the CLI."""

import argparse
import gzip
from pathlib import Path
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[1]


def export_set(cli, directory, list_args, generate_args, generated, check, errors):
    listing = subprocess.check_output([cli, "list", *list_args], encoding="utf-8")
    names = [row.split("\t")[0] for row in listing.splitlines()[1:]]
    if not check:
        directory.mkdir(parents=True, exist_ok=True)
    largest = (0, "")
    for name in names:
        subprocess.run([cli, "generate", name, *generate_args, "--out", generated], check=True)
        svg = generated.read_bytes()
        path = directory / f"{name}.svg"
        size = len(gzip.compress(svg, compresslevel=9, mtime=0))
        largest = max(largest, (size, name))
        if size > 2048:
            errors.append(f"{path.relative_to(ROOT)}: {size} gzip bytes exceeds 2048")
        if check:
            if not path.is_file() or path.read_bytes() != svg:
                errors.append(f"Missing or outdated: {path.relative_to(ROOT)}")
        else:
            path.write_bytes(svg)
    for path in sorted(directory.glob("*.svg")):
        if path.stem not in names:
            errors.append(f"SVG outside the catalog: {path.relative_to(ROOT)}")
    print(f"{directory.relative_to(ROOT)}: {len(names)} SVGs. Largest gzip size: {largest[0]} bytes ({largest[1]}).")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path, help="path to the built rust-motion-icons executable")
    parser.add_argument("--check", action="store_true", help="verify the files without updating them")
    args = parser.parse_args()
    cli = args.cli.resolve()
    directory = ROOT / "references"
    errors = []
    with tempfile.TemporaryDirectory() as tmp:
        generated = Path(tmp) / "output"
        export_set(cli, directory, [], [], generated, args.check, errors)
        detail = ["--detail", "detailed"]
        export_set(cli, directory / "detailed", detail, [*detail, "--size", "512"], generated, args.check, errors)
        export_set(cli, ROOT / "docs" / "widescreen", ["--wide"], [*detail, "--size", "1920x1080"], generated, args.check, errors)
        preview = ROOT / "docs" / "preview.html"
        subprocess.run([cli, "preview", "--out", generated if args.check else preview], check=True)
        if args.check and (not preview.is_file() or preview.read_bytes() != generated.read_bytes()):
            errors.append("Missing or outdated: docs/preview.html")
    if errors:
        sys.exit("\n".join(errors))


if __name__ == "__main__":
    main()
