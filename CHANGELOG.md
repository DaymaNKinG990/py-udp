# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2024-12-19

### Added
- Initial release of py-udp
- High-performance UDP server implementation with Rust backend
- High-performance UDP client implementation with Rust backend
- Message handler system for processing incoming UDP messages
- Async I/O support using Tokio runtime
- Cross-platform support (Windows, macOS, Linux)
- Type-safe Python API with full type hints
- Thread-safe concurrent access
- Channel-based communication between Rust and Python
- Comprehensive test suite
- Example echo server and client
- Full documentation with API reference

### Features
- `UdpServer` class for creating UDP servers
- `UdpClient` class for creating UDP clients
- `MessageHandler` base class for custom message processing
- Automatic message handling with callback system
- Non-blocking send operations
- Efficient async I/O operations
- Memory-safe operations with Rust backend

### Technical Details
- Built with PyO3 for Python bindings
- Uses Tokio for async runtime
- Rust implementation for core networking functionality
- Python wrapper for user-friendly API
- Zero-copy operations where possible
- Proper error handling and type safety 