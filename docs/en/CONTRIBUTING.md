# Contributing Guidelines (CONTRIBUTING.md) - common_lib

**English** | [日本語版](../ja/CONTRIBUTING.md)

Thank you for your interest in contributing to `common_lib`! We welcome bug reports, feature requests, and code contributions.

To ensure a smooth collaboration, please follow the guidelines below.

---

## 1. Local Development Flow

### Prerequisites
Make sure you have Rust (stable, 2024 edition or newer) installed.

### Pre-commit Validation Process
Before submitting a pull request or committing changes, you must run the following validation pipeline locally and ensure all checks pass with zero errors and warnings:

1. **Unit Tests & Doc-tests**:
   ```bash
   cargo test --all-features --all-targets
   cargo test --all-features --doc
   ```
2. **Clippy (Linter)**:
   Ensure code conforms to Rust idiomatic styles and has no warnings:
   ```bash
   cargo clippy --all-features --all-targets -- -D warnings
   ```
3. **Rustfmt (Formatter)**:
   Ensure code formatting conforms strictly to standard Rust guidelines:
   ```bash
   cargo fmt --check
   ```
4. **Rustdoc Build**:
   ```bash
   cargo doc --all-features --no-deps --document-private-items
   ```

---

## 2. Coding Guidelines

- **Unit Testing**: If you add a new feature or modify core logic, you should add or expand unit tests.
- **Documentation**: All public APIs (`pub fn`, `pub struct`, `pub enum`) must be documented with doc comments (`///`). If API specifications change, remember to update `docs/en/SPEC.md` and `docs/en/DIAGRAM.md` (and their Japanese counterparts in `docs/ja/`).
- **Config & Workflow Protection**: Do not modify files under `.github/workflows/`, `.github/dependabot.yml`, or `.gitattributes` without explicit approval and recording the changes in `docs/en/CHANGELOG.md` and `docs/ja/CHANGELOG.md`.

---

## 3. How to Contribute

### Step 1: Open an Issue / Propose Changes

If you find a bug or want to propose a feature, please open an issue first to discuss it.

### Step 2: Create a Branch

Work on a separate branch for your changes:

```bash
git checkout -b feature/your-feature-name
```

### Step 3: Implement and Document

Write your code, add unit tests, and update documentation as needed in both English (`docs/en/`) and Japanese (`docs/ja/`).

### Step 4: Record Changes in CHANGELOG.md

Every contribution must add a record of changes in `docs/en/CHANGELOG.md` and `docs/ja/CHANGELOG.md`. Follow the [Keep a Changelog](https://keepachangelog.com/en/1.0.0/) format:

- `Added`: for new features.
- `Fixed`: for bug fixes.
- `Optimized`: for performance improvements.
- `Removed`: for deprecated features.

### Step 5: Submit a Pull Request
Push your branch to your repository and open a Pull Request. Once CI passes and code review is complete, your changes will be merged.

---

Thank you for helping us keep `common_lib` reliable and robust!
