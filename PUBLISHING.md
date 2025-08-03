# Publishing py-udp to PyPI

This document describes how to publish the py-udp package to PyPI.

## Prerequisites

1. **PyPI Account**: Create an account on [PyPI](https://pypi.org/account/register/)
2. **Test PyPI Account**: Create an account on [Test PyPI](https://test.pypi.org/account/register/)
3. **API Tokens**: Generate API tokens for both PyPI and Test PyPI
4. **Build Tools**: Ensure you have the required tools installed

## Installation

Install required tools:

```bash
uv add twine --dev
```

## Building the Package

1. **Clean previous builds**:
   ```bash
   rm -rf dist/ target/wheels/
   ```

2. **Build the package**:
   ```bash
   uv run maturin build --release
   ```

3. **Check the package**:
   ```bash
   uv run twine check target/wheels/*
   ```

## Publishing

### Step 1: Test PyPI (Recommended)

First, publish to Test PyPI to verify everything works:

```bash
uv run twine upload --repository testpypi target/wheels/*
```

You'll be prompted for your Test PyPI credentials.

### Step 2: Test Installation

Test the package from Test PyPI:

```bash
pip install --index-url https://test.pypi.org/simple/ py-udp
```

### Step 3: PyPI (Production)

If everything works on Test PyPI, publish to the main PyPI:

```bash
uv run twine upload target/wheels/*
```

You'll be prompted for your PyPI credentials.

## Using the Script

Alternatively, use the provided script:

```bash
python publish.py
```

This script will:
1. Check prerequisites
2. Build the package
3. Check the package
4. Ask you what to do (Test PyPI, PyPI, or just build)

## Configuration

### Environment Variables

You can set up environment variables to avoid entering credentials:

```bash
export TWINE_USERNAME=your_username
export TWINE_PASSWORD=your_api_token
```

### Configuration Files

Create `~/.pypirc` for automatic authentication:

```ini
[distutils]
index-servers =
    pypi
    testpypi

[pypi]
username = your_username
password = your_api_token

[testpypi]
repository = https://test.pypi.org/legacy/
username = your_username
password = your_test_api_token
```

## Version Management

Before publishing a new version:

1. Update version in `pyproject.toml`
2. Update `CHANGELOG.md`
3. Commit changes
4. Tag the release

## Troubleshooting

### Common Issues

1. **Authentication Failed**: Check your API tokens
2. **Package Already Exists**: Increment the version number
3. **Build Errors**: Check that all dependencies are correct
4. **Import Errors**: Test the package locally before publishing

### Testing Locally

Test the package locally before publishing:

```bash
# Install in development mode
uv run maturin develop

# Test import
python -c "from py_udp import UdpServer, UdpClient; print('✅ Import successful!')"

# Run tests
uv run pytest tests/
```

## Security Notes

- Never commit API tokens to version control
- Use API tokens instead of passwords
- Regularly rotate your API tokens
- Use Test PyPI for testing before publishing to production

## Links

- [PyPI](https://pypi.org/)
- [Test PyPI](https://test.pypi.org/)
- [Twine Documentation](https://twine.readthedocs.io/)
- [Maturin Documentation](https://www.maturin.rs/) 