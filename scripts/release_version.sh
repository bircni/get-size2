#!/usr/bin/env bash

# read input version
version="$1"

set -e

# Function to print errors only
err() { echo "$@" 1>&2; }

# check that an exact version is provided
if ! [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+ ]]; then
    err "No version provided. Usage: $0 <version>, an exact version like 0.12.1"
    exit 1
fi

# Check if git-cliff is installed
if ! command -v git-cliff &> /dev/null; then
    err "git-cliff is not installed. Please install it with:"
    err "    cargo install git-cliff --locked"
    exit 1
fi

# Check if cargo-verset is installed
if ! command -v cargo-verset &> /dev/null; then
    err "cargo-verset is not installed. Please install it with:"
    err "    cargo install cargo-verset --version ^0.4 --locked"
    exit 1
fi

# A version which is already tagged has been released before.
if git rev-parse -q --verify "refs/tags/$version" >/dev/null; then
    err "Tag $version already exists. No changes made."
    exit 1
fi

echo "Releasing version: $version"
echo "Updating version in Cargo.toml..."
cargo verset package "$version"
cargo verset dependency get-size-derive2 "$version"
echo "Version updated successfully in Cargo.toml."

# Generate the changelog
echo "Generating changelog..."
git cliff --output CHANGELOG.md -t "$version"
echo "Changelog generated successfully."
# Ask for confirmation before committing
echo "Do you want to commit the changes? (y/n)"
read -r answer
if [ "$answer" != "y" ]; then
    echo "Changes not committed. Exiting."
    exit 0
fi

# Commit changes
git add Cargo.toml CHANGELOG.md
git commit -m "release($version)"
git tag -a "$version" -m "Release $version"

echo "Changes committed and tagged with version $version."
echo "Push them with: git push origin HEAD \"$version\""
echo "Once CI passes for the tag, it publishes both crates and creates the GitHub release."