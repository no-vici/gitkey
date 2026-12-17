#!/usr/bin/env python3
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT_FILE = ROOT / "gitkey_codebase.txt"

IGNORE_DIRS = {".git", "target", ".github", "assets", "__pycache__"}
IGNORE_EXTS = {
    ".svg", ".png", ".jpg", ".jpeg", ".gif", ".ico", ".webp",
    ".pdf", ".lock", ".zst", ".tar", ".gz", ".bin",
}
IGNORE_FILES = {"Cargo.lock", "codebase_dump.txt", "scripts/dump_codebase.py"}


def main() -> None:
    chunks = []
    for path in sorted(ROOT.rglob("*")):
        if path.is_dir():
            continue
        if any(part in IGNORE_DIRS for part in path.parts):
            continue
        if path.name in IGNORE_FILES or path.suffix.lower() in IGNORE_EXTS:
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        rel = path.relative_to(ROOT)
        chunks.append(f"=== {rel} ===\n{text}\n")

    OUT_FILE.write_text("\n".join(chunks), encoding="utf-8")
    print(f"Wrote {len(chunks)} files to {OUT_FILE}")


if __name__ == "__main__":
    main()
