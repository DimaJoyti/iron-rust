.PHONY: test test-unit test-integration test-all test-verbose test-coverage help clean

# Default target
help:
	@echo "Iron Test Suite"
	@echo ""
	@echo "Available targets:"
	@echo "  test              - Run all tests"
	@echo "  test-unit         - Run unit tests only"
	@echo "  test-integration  - Run integration tests only"
	@echo "  test-verbose      - Run tests with verbose output"
	@echo "  test-coverage     - Generate test coverage report"
	@echo "  test-watch        - Run tests in watch mode"
	@echo "  clean             - Clean test artifacts"
	@echo "  lint              - Run linter"
	@echo "  fmt               - Format code"
	@echo "  check             - Check code without building"

# Run all tests
test:
	@echo "Running all tests..."
	@cargo test --workspace

# Run unit tests only (iron-macros)
test-unit:
	@echo "Running unit tests..."
	@cargo test --package iron-macros --lib

# Run integration tests only (iron-core)
test-integration:
	@echo "Running integration tests..."
	@cargo test --package iron-core --test integration_tests

# Run all tests with all features
test-all:
	@echo "Running all tests with all features..."
	@cargo test --workspace --all-features --all-targets

# Run tests with verbose output
test-verbose:
	@echo "Running tests with verbose output..."
	@cargo test --workspace --verbose -- --nocapture

# Generate test coverage
test-coverage:
	@echo "Generating test coverage..."
	@cargo tarpaulin --workspace --out Html --output-dir coverage
	@echo "Coverage report generated in coverage/index.html"

# Run tests in watch mode (requires cargo-watch)
test-watch:
	@echo "Running tests in watch mode..."
	@cargo watch -x test

# Run specific test by name
test-one:
	@echo "Usage: make test-one TEST=test_name"
	@cargo test $(TEST) -- --nocapture

# Run ignored tests
test-ignored:
	@echo "Running ignored tests..."
	@cargo test --workspace -- --ignored

# Clean test artifacts
clean:
	@echo "Cleaning test artifacts..."
	@cargo clean
	@rm -rf coverage/

# Run linter
lint:
	@echo "Running clippy..."
	@cargo clippy --workspace --all-targets --all-features -- -D warnings

# Format code
fmt:
	@echo "Formatting code..."
	@cargo fmt --all

# Check formatting
fmt-check:
	@echo "Checking code format..."
	@cargo fmt --all -- --check

# Check code without building
check:
	@echo "Checking code..."
	@cargo check --workspace --all-targets --all-features

# Build documentation
docs:
	@echo "Building documentation..."
	@cargo doc --workspace --all-features --no-deps --open

# Run all quality checks
quality: fmt-check lint test
	@echo "All quality checks passed!"

# Install test dependencies
install-deps:
	@echo "Installing test dependencies..."
	@cargo install cargo-tarpaulin cargo-watch cargo-audit

# Run security audit
audit:
	@echo "Running security audit..."
	@cargo audit

# Benchmark tests (if any)
bench:
	@echo "Running benchmarks..."
	@cargo bench --workspace

# Run tests for a specific package
test-macros:
	@echo "Testing iron-macros..."
	@cargo test --package iron-macros

test-core:
	@echo "Testing iron-core..."
	@cargo test --package iron-core

test-cli:
	@echo "Testing iron-cli..."
	@cargo test --package iron-cli

# CI simulation (runs same checks as CI)
ci:
	@echo "Running CI checks locally..."
	@$(MAKE) fmt-check
	@$(MAKE) lint
	@$(MAKE) test-all
	@$(MAKE) docs
	@echo "CI simulation complete!"
