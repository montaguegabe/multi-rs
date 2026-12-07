#!/usr/bin/env bash
# Set the release version: the workspace version in Cargo.toml and the version
# the CLI crate requires of the core crate (they are always released together).
# The release workflow runs this before building wheels and publishing crates.
#
# Usage: scripts/set-version.sh <version>
set -euo pipefail
version="${1:?usage: $0 <version>}"
perl -pi -e 's/^version = "[^"]+"/version = "'"$version"'"/' Cargo.toml
perl -pi -e 's/^(multi-core = \{ path = "\.\.\/multi-core", version = ")[^"]+/${1}'"$version"'/' crates/multi-cli/Cargo.toml
grep -m1 '^version' Cargo.toml
grep -m1 '^multi-core' crates/multi-cli/Cargo.toml
