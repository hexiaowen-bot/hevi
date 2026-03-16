#!/bin/bash
# hevi - Environment Bootstrap Script (Unix/macOS)
# This script sets up the development environment for hevi

set -e

echo "================================"
echo "hevi - Environment Setup"
echo "================================"
echo ""

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Function to print colored output
print_info() {
    echo -e "${GREEN}[INFO]${NC} $1"
}

print_warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if running in the correct directory
if [ ! -f "feature-list.json" ]; then
    print_error "Please run this script from the project root directory"
    exit 1
fi

print_info "Checking Rust installation..."

# Check Rust
if command -v rustc &> /dev/null; then
    RUST_VERSION=$(rustc --version)
    print_info "Found: $RUST_VERSION"
    
    # Check minimum version (1.75)
    REQUIRED_VERSION="1.75"
    CURRENT_VERSION=$(rustc --version | cut -d' ' -f2)
    
    if [ "$(printf '%s\n' "$REQUIRED_VERSION" "$CURRENT_VERSION" | sort -V | head -n1)" = "$REQUIRED_VERSION" ]; then 
        print_info "Rust version is sufficient (>= $REQUIRED_VERSION)"
    else
        print_warn "Rust version $CURRENT_VERSION is older than required $REQUIRED_VERSION"
        print_info "Updating Rust..."
        rustup update
    fi
else
    print_error "Rust not found. Please install Rust: https://rustup.rs/"
    exit 1
fi

# Check Cargo
if command -v cargo &> /dev/null; then
    CARGO_VERSION=$(cargo --version)
    print_info "Found: $CARGO_VERSION"
else
    print_error "Cargo not found. Please install Rust: https://rustup.rs/"
    exit 1
fi

print_info "Checking required tools..."

# Check cargo-tarpaulin
if command -v cargo-tarpaulin &> /dev/null || cargo install --list | grep -q "cargo-tarpaulin"; then
    print_info "cargo-tarpaulin is installed"
else
    print_info "Installing cargo-tarpaulin..."
    cargo install cargo-tarpaulin
fi

# Check cargo-mutants
if command -v cargo-mutants &> /dev/null || cargo install --list | grep -q "cargo-mutants"; then
    print_info "cargo-mutants is installed"
else
    print_info "Installing cargo-mutants..."
    cargo install cargo-mutants
fi

# Check cargo-watch (optional but recommended)
if command -v cargo-watch &> /dev/null || cargo install --list | grep -q "cargo-watch"; then
    print_info "cargo-watch is installed"
else
    print_warn "cargo-watch not found. Install with: cargo install cargo-watch"
fi

print_info "Checking system dependencies..."

# Check for required libraries
if [[ "$OSTYPE" == "linux-gnu"* ]]; then
    # Linux
    if command -v apt-get &> /dev/null; then
        # Debian/Ubuntu
        print_info "Checking Debian/Ubuntu dependencies..."
        if ! dpkg -l | grep -q "libssl-dev"; then
            print_warn "libssl-dev not found. Install with: sudo apt-get install libssl-dev"
        fi
        if ! dpkg -l | grep -q "libsqlite3-dev"; then
            print_warn "libsqlite3-dev not found. Install with: sudo apt-get install libsqlite3-dev"
        fi
    elif command -v dnf &> /dev/null; then
        # Fedora
        print_info "Checking Fedora dependencies..."
        if ! rpm -qa | grep -q "openssl-devel"; then
            print_warn "openssl-devel not found. Install with: sudo dnf install openssl-devel"
        fi
        if ! rpm -qa | grep -q "sqlite-devel"; then
            print_warn "sqlite-devel not found. Install with: sudo dnf install sqlite-devel"
        fi
    fi
elif [[ "$OSTYPE" == "darwin"* ]]; then
    # macOS
    print_info "macOS detected"
    if command -v brew &> /dev/null; then
        print_info "Homebrew found"
    else
        print_warn "Homebrew not found. Consider installing it: https://brew.sh/"
    fi
fi

print_info "Creating project directories..."

# Create necessary directories
mkdir -p data
mkdir -p logs
mkdir -p crates

print_info "Setting up configuration..."

# Create example config if not exists
if [ ! -f "hevi.toml" ]; then
    if [ -f "hevi.toml.example" ]; then
        cp hevi.toml.example hevi.toml
        print_info "Created hevi.toml from example"
    else
        print_warn "hevi.toml.example not found. You'll need to create hevi.toml manually."
    fi
fi

print_info "Verifying project structure..."

# Check workspace Cargo.toml
if [ ! -f "Cargo.toml" ]; then
    print_warn "Cargo.toml not found. This should be created during project scaffolding."
fi

print_info "Running initial build check..."

# Try to build (this will download dependencies)
if [ -f "Cargo.toml" ]; then
    print_info "Building project (this may take a while)..."
    cargo check 2>&1 | head -20 || true
    print_info "Initial check complete"
fi

print_info "Verifying tools work..."

# Verify test command
cargo test --help > /dev/null 2>&1 && print_info "cargo test: OK" || print_warn "cargo test: FAILED"

# Verify coverage tool
cargo tarpaulin --version > /dev/null 2>&1 && print_info "cargo-tarpaulin: OK" || print_warn "cargo-tarpaulin: FAILED"

# Verify mutation tool
cargo mutants --version > /dev/null 2>&1 && print_info "cargo-mutants: OK" || print_warn "cargo-mutants: FAILED"

echo ""
echo "================================"
print_info "Environment setup complete!"
echo "================================"
echo ""
echo "Next steps:"
echo "  1. Review and edit hevi.toml configuration"
echo "  2. Run tests: cargo test"
echo "  3. Check coverage: cargo tarpaulin"
echo "  4. Start development!"
echo ""
echo "See long-task-guide.md for detailed workflow."
