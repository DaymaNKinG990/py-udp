#!/usr/bin/env python3
"""
Build script for py-udp project.

This script automates the build process for the Python-Rust UDP library.
"""

import subprocess
import sys
import os
from pathlib import Path


def run_command(cmd: list, description: str, cwd: str = None) -> bool:
    """Run a command and handle errors."""
    print(f"🔄 {description}...")
    try:
        result = subprocess.run(cmd, check=True, capture_output=True, text=True, cwd=cwd)
        print(f"✅ {description} completed successfully")
        return True
    except subprocess.CalledProcessError as e:
        print(f"❌ {description} failed:")
        print(f"Command: {' '.join(cmd)}")
        print(f"Error: {e.stderr}")
        return False


def check_rust() -> bool:
    """Check if Rust is installed."""
    return run_command(["rustc", "--version"], "Checking Rust installation")


def check_python() -> bool:
    """Check Python version."""
    version = sys.version_info
    if version.major < 3 or (version.major == 3 and version.minor < 8):
        print(f"❌ Python 3.8+ required, found {version.major}.{version.minor}")
        return False
    print(f"✅ Python {version.major}.{version.minor}.{version.micro} found")
    return True


def check_uv() -> bool:
    """Check if uv is installed."""
    return run_command(["uv", "--version"], "Checking uv installation")


def install_maturin() -> bool:
    """Install maturin using uv."""
    return run_command(["uv", "add", "maturin"], "Installing maturin with uv")


def build_project() -> bool:
    """Build the Rust extension."""
    return run_command(["uv", "run", "maturin", "develop"], "Building Rust extension")


def install_dependencies() -> bool:
    """Install Python dependencies using uv."""
    return run_command(["uv", "sync"], "Installing Python dependencies")


def run_tests() -> bool:
    """Run the test suite using uv."""
    return run_command(["uv", "run", "pytest", "tests/", "-v"], "Running tests")


def main():
    """Main build process."""
    print("🚀 Starting py-udp build process...")
    
    # Check prerequisites
    if not check_python():
        sys.exit(1)
    
    if not check_rust():
        print("❌ Rust not found. Please install Rust from https://rustup.rs/")
        sys.exit(1)
    
    if not check_uv():
        print("❌ uv not found. Please install uv from https://docs.astral.sh/uv/")
        sys.exit(1)
    
    # Install maturin
    if not install_maturin():
        sys.exit(1)
    
    # Build project
    if not build_project():
        sys.exit(1)
    
    # Install dependencies
    if not install_dependencies():
        sys.exit(1)
    
    # Run tests
    if not run_tests():
        print("⚠️  Tests failed, but build completed")
    
    print("🎉 Build process completed successfully!")
    print("\n📖 Next steps:")
    print("1. Try the examples: uv run python examples/server_example.py")
    print("2. Check the documentation: README.md")
    print("3. Import the library: from py_udp import UdpServer, UdpClient")
    print("\n🔧 Development notes:")
    print("- Build extension: uv run maturin develop")
    print("- Install dependencies: uv sync")
    print("- Run tests: uv run pytest tests/")


if __name__ == "__main__":
    main() 