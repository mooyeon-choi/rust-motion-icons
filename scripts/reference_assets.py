"""Regenerate the checked-in reference SVGs and single-file catalog with the CLI."""

import argparse
import gzip
from pathlib import Path
import subprocess
import sys
import tempfile


ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path, help="path to the built rust-motion-icons executable")
    parser.add_argument("--check", action="store_true", help="verify the files without updating them")
    args = parser.parse_args()
    cli = args.cli.resolve()
    output = subprocess.check_output([cli, "list"], encoding="utf-8")
    names = [row.split("\t")[0] for row in output.splitlines()[1:]]
    directory = ROOT / "references"
    if not args.check:
        directory.mkdir(exist_ok=True)
    errors = []
    largest = (0, "")
    with tempfile.TemporaryDirectory() as tmp:
        generated = Path(tmp) / "output"
        for name in names:
            subprocess.run([cli, "generate", name, "--out", generated], check=True)
            svg = generated.read_bytes()
            size = len(gzip.compress(svg, compresslevel=9, mtime=0))
            largest = max(largest, (size, name))
            if size > 2048:
                errors.append(f"{name}: {size} gzip bytes exceeds 2048")
            path = directory / f"{name}.svg"
            if args.check:
                if not path.is_file() or path.read_bytes() != svg:
                    errors.append(f"Missing or outdated: {path.relative_to(ROOT)}")
            else:
                path.write_bytes(svg)
        preview = ROOT / "docs" / "preview.html"
        subprocess.run([cli, "preview", "--out", generated if args.check else preview], check=True)
        if args.check and (not preview.is_file() or preview.read_bytes() != generated.read_bytes()):
            errors.append("Missing or outdated: docs/preview.html")
    extra = {path.stem for path in directory.glob("*.svg")} - set(names)
    if extra:
        errors.append("SVGs outside the catalog: " + ", ".join(sorted(extra)))
    if errors:
        sys.exit("\n".join(errors))
    print(f"{len(names)} SVGs. Largest gzip size: {largest[0]} bytes ({largest[1]}).")


if __name__ == "__main__":
    main()
