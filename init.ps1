# hevi - Environment Bootstrap Script (PowerShell)
# This script sets up the development environment for hevi

$ErrorActionPreference = "Stop"

Write-Host "================================" -ForegroundColor Green
Write-Host "hevi - Environment Setup" -ForegroundColor Green
Write-Host "================================" -ForegroundColor Green
Write-Host ""

# Function to print colored output
function Print-Info($message) {
    Write-Host "[INFO] $message" -ForegroundColor Green
}

function Print-Warn($message) {
    Write-Host "[WARN] $message" -ForegroundColor Yellow
}

function Print-Error($message) {
    Write-Host "[ERROR] $message" -ForegroundColor Red
}

# Check if running in the correct directory
if (-not (Test-Path "feature-list.json")) {
    Print-Error "Please run this script from the project root directory"
    exit 1
}

Print-Info "Checking Rust installation..."

# Check Rust
try {
    $rustVersion = rustc --version
    Print-Info "Found: $rustVersion"
    
    # Check minimum version (1.75)
    $requiredVersion = [Version]"1.75.0"
    $versionString = ($rustVersion -split ' ')[1]
    $currentVersion = [Version]$versionString
    
    if ($currentVersion -ge $requiredVersion) {
        Print-Info "Rust version is sufficient (>= 1.75)"
    } else {
        Print-Warn "Rust version $currentVersion is older than required $requiredVersion"
        Print-Info "Updating Rust..."
        rustup update
    }
} catch {
    Print-Error "Rust not found. Please install Rust: https://rustup.rs/"
    exit 1
}

# Check Cargo
try {
    $cargoVersion = cargo --version
    Print-Info "Found: $cargoVersion"
} catch {
    Print-Error "Cargo not found. Please install Rust: https://rustup.rs/"
    exit 1
}

Print-Info "Checking required tools..."

# Check cargo-tarpaulin
$cargoTools = cargo install --list
if ($cargoTools -match "cargo-tarpaulin") {
    Print-Info "cargo-tarpaulin is installed"
} else {
    Print-Info "Installing cargo-tarpaulin..."
    cargo install cargo-tarpaulin
}

# Check cargo-mutants
if ($cargoTools -match "cargo-mutants") {
    Print-Info "cargo-mutants is installed"
} else {
    Print-Info "Installing cargo-mutants..."
    cargo install cargo-mutants
}

# Check cargo-watch (optional but recommended)
if ($cargoTools -match "cargo-watch") {
    Print-Info "cargo-watch is installed"
} else {
    Print-Warn "cargo-watch not found. Install with: cargo install cargo-watch"
}

Print-Info "Creating project directories..."

# Create necessary directories
New-Item -ItemType Directory -Force -Path "data" | Out-Null
New-Item -ItemType Directory -Force -Path "logs" | Out-Null
New-Item -ItemType Directory -Force -Path "crates" | Out-Null

Print-Info "Setting up configuration..."

# Create example config if not exists
if (-not (Test-Path "hevi.toml")) {
    if (Test-Path "hevi.toml.example") {
        Copy-Item "hevi.toml.example" "hevi.toml"
        Print-Info "Created hevi.toml from example"
    } else {
        Print-Warn "hevi.toml.example not found. You'll need to create hevi.toml manually."
    }
}

Print-Info "Verifying project structure..."

# Check workspace Cargo.toml
if (-not (Test-Path "Cargo.toml")) {
    Print-Warn "Cargo.toml not found. This should be created during project scaffolding."
}

Print-Info "Running initial build check..."

# Try to build (this will download dependencies)
if (Test-Path "Cargo.toml") {
    Print-Info "Building project (this may take a while)..."
    cargo check 2>&1 | Select-Object -First 20
    Print-Info "Initial check complete"
}

Print-Info "Verifying tools work..."

# Verify test command
try {
    cargo test --help | Out-Null
    Print-Info "cargo test: OK"
} catch {
    Print-Warn "cargo test: FAILED"
}

# Verify coverage tool
try {
    cargo tarpaulin --version | Out-Null
    Print-Info "cargo-tarpaulin: OK"
} catch {
    Print-Warn "cargo-tarpaulin: FAILED"
}

# Verify mutation tool
try {
    cargo mutants --version | Out-Null
    Print-Info "cargo-mutants: OK"
} catch {
    Print-Warn "cargo-mutants: FAILED"
}

Write-Host ""
Write-Host "================================" -ForegroundColor Green
Print-Info "Environment setup complete!"
Write-Host "================================" -ForegroundColor Green
Write-Host ""
Write-Host "Next steps:"
Write-Host "  1. Review and edit hevi.toml configuration"
Write-Host "  2. Run tests: cargo test"
Write-Host "  3. Check coverage: cargo tarpaulin"
Write-Host "  4. Start development!"
Write-Host ""
Write-Host "See long-task-guide.md for detailed workflow."
