#!/bin/bash
# Sets the version everywhere it lives, commits it and tags it.
# Usage: ./prepare-release.sh 3.0.1
set -eo pipefail

VERSION="$1"
if [[ ! "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "Usage: ./prepare-release.sh <major.minor.patch>" >&2
    exit 1
fi
if [ -n "$(git status --porcelain)" ]; then
    echo "Commit or stash your changes first." >&2
    exit 1
fi

export VERSION
# The app reads its version from src-tauri/Cargo.toml; the lock files must agree or CI's --locked build fails.
perl -pi -e 's/^version = "[^"]+"/version = "$ENV{VERSION}"/' src-tauri/Cargo.toml src-tauri/core/Cargo.toml
perl -0pi -e 's/(name = "notlok(?:-core)?"\nversion = ")[^"]+/$1$ENV{VERSION}/g' src-tauri/Cargo.lock
perl -0pi -e 's/("name": "notlok",\n\s+"version": ")[^"]+/$1$ENV{VERSION}/g' package.json package-lock.json

git commit -qam "Release v$VERSION"
git tag -a "v$VERSION" -m "Release v$VERSION"
echo "Tagged v$VERSION. Publish it with: git push origin main --tags"
echo "GitHub Actions then builds the installers and drafts the release."
