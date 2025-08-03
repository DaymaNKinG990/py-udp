#!/usr/bin/env python3
"""
Script for publishing py-udp to PyPI.
"""

import subprocess
import sys
import os
from pathlib import Path


def run_command(cmd: list, description: str) -> bool:
    """Run a command and handle errors."""
    print(f"🔄 {description}...")
    try:
        result = subprocess.run(cmd, check=True, capture_output=True, text=True)
        print(f"✅ {description} completed successfully")
        return True
    except subprocess.CalledProcessError as e:
        print(f"❌ {description} failed:")
        print(f"Command: {' '.join(cmd)}")
        print(f"Error: {e.stderr}")
        return False


def check_prerequisites() -> bool:
    """Check if all prerequisites are met."""
    print("🔍 Checking prerequisites...")
    
    # Check if we're in the right directory
    if not Path("pyproject.toml").exists():
        print("❌ pyproject.toml not found. Make sure you're in the project root.")
        return False
    
    # Check if maturin is available
    if not run_command(["maturin", "--version"], "Checking maturin"):
        print("❌ maturin not found. Install it with: pip install maturin")
        return False
    
    # Check if twine is available
    if not run_command(["twine", "--version"], "Checking twine"):
        print("❌ twine not found. Install it with: pip install twine")
        return False
    
    return True


def build_package() -> bool:
    """Build the package for distribution."""
    print("🔨 Building package...")
    
    # Clean previous builds
    if Path("dist").exists():
        import shutil
        shutil.rmtree("dist")
    
    # Build with maturin
    if not run_command(["maturin", "build", "--release"], "Building package"):
        return False
    
    return True


def check_package() -> bool:
    """Check the built package."""
    print("🔍 Checking package...")
    
    # Check with twine
    if not run_command(["twine", "check", "dist/*"], "Checking package with twine"):
        return False
    
    return True


def upload_to_test_pypi() -> bool:
    """Upload to Test PyPI."""
    print("📤 Uploading to Test PyPI...")
    
    if not run_command(["twine", "upload", "--repository", "testpypi", "dist/*"], "Uploading to Test PyPI"):
        return False
    
    return True


def upload_to_pypi() -> bool:
    """Upload to PyPI."""
    print("📤 Uploading to PyPI...")
    
    if not run_command(["twine", "upload", "dist/*"], "Uploading to PyPI"):
        return False
    
    return True


def main():
    """Main function."""
    print("🚀 Starting py-udp publication process...")
    
    # Check prerequisites
    if not check_prerequisites():
        sys.exit(1)
    
    # Build package
    if not build_package():
        print("❌ Build failed")
        sys.exit(1)
    
    # Check package
    if not check_package():
        print("❌ Package check failed")
        sys.exit(1)
    
    # Ask user what to do
    print("\n📋 What would you like to do?")
    print("1. Upload to Test PyPI (recommended first)")
    print("2. Upload to PyPI (production)")
    print("3. Just build and check (no upload)")
    
    choice = input("\nEnter your choice (1-3): ").strip()
    
    if choice == "1":
        if upload_to_test_pypi():
            print("🎉 Successfully uploaded to Test PyPI!")
            print("You can test the package with: pip install --index-url https://test.pypi.org/simple/ py-udp")
        else:
            print("❌ Failed to upload to Test PyPI")
            sys.exit(1)
    elif choice == "2":
        confirm = input("Are you sure you want to upload to PyPI? (yes/no): ").strip().lower()
        if confirm == "yes":
            if upload_to_pypi():
                print("🎉 Successfully uploaded to PyPI!")
                print("Package is now available at: https://pypi.org/project/py-udp/")
            else:
                print("❌ Failed to upload to PyPI")
                sys.exit(1)
        else:
            print("Upload cancelled")
    elif choice == "3":
        print("✅ Package built and checked successfully")
    else:
        print("❌ Invalid choice")
        sys.exit(1)


if __name__ == "__main__":
    main() 