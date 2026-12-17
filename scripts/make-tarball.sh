#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-0.1.0}"
OUT="gitkey-${VERSION}.tar.gz"

echo "Creating ${OUT}..."
tar --exclude='.git' \
    --exclude='target' \
    --exclude='codebase_dump.txt' \
    --exclude='*.tar.gz' \
    --transform "s,^\.,gitkey-${VERSION}," \
    -czf "${OUT}" .

echo "Created ${OUT}"
