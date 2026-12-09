# Usage: release_version.ps1 <version>, an exact version like 0.12.1
param (
    [Parameter(Mandatory = $true)][string]$version
)

# Stops the release when a native command fails, like `set -e` in the bash script.
function Assert-Success([string]$step) {
    if ($LASTEXITCODE -ne 0) {
        Write-Host "$step failed. Stopping the release."
        exit 1
    }
}

if ($version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+') {
    Write-Host "No version provided. Usage: release_version.ps1 <version>, an exact version like 0.12.1"
    exit 1
}

# Check if git cliff is installed
if (-not (Get-Command git-cliff -ErrorAction SilentlyContinue)) {
    Write-Host "git cliff is not installed. Installing it now..."
    # Install git cliff using Winget
    winget install -e --id orhun.git-cliff -s winget
    Assert-Success "Installing git cliff"
    Write-Host "git cliff installed successfully."
}
# Check if cargo-verset is installed
if (-not (Get-Command cargo-verset -ErrorAction SilentlyContinue)) {
    Write-Host "cargo-verset is not installed. Please install it with cargo install cargo-verset --version ^0.4 --locked"
    exit 1
}

# A version which is already tagged has been released before.
git rev-parse -q --verify "refs/tags/$version" *> $null
if ($LASTEXITCODE -eq 0) {
    Write-Host "Tag $version already exists. No changes made."
    exit 1
}

Write-Host "Releasing version: $version"
Write-Host "Updating version in Cargo.toml..."
# Update the version in Cargo.toml
cargo verset package $version
Assert-Success "Updating the package version"
cargo verset dependency get-size-derive2 $version
Assert-Success "Updating the get-size-derive2 dependency"
Write-Host "Version updated successfully in Cargo.toml."
# Generate the changelog
Write-Host "Generating changelog..."
git cliff --output CHANGELOG.md -t $version
Assert-Success "Generating the changelog"
Write-Host "Changelog generated successfully."
# Ask for confirmation before committing
Write-Host "Please review the changes in Cargo.toml and CHANGELOG.md."
$confirmation = Read-Host "Do you want to commit the changes? (y/n)"
if ($confirmation -ne 'y') {
    Write-Host "Changes not committed. Exiting."
    exit 0
}
# Commit the changes
git add Cargo.toml CHANGELOG.md
Assert-Success "Staging the changes"
git commit -m "release($version)"
Assert-Success "Committing the release"
git tag -a $version -m "Release $version"
Assert-Success "Tagging the release"

Write-Host "Changes committed and tagged with version $version."
Write-Host "Push them with: git push origin HEAD $version"
Write-Host "Once CI passes for the tag, it publishes both crates and creates the GitHub release."
