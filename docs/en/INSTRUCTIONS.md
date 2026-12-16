# AI Coding Instructions (INSTRUCTIONS.md) - common_lib

**English** | [日本語版](../ja/INSTRUCTIONS.md)

Guidelines, conventions, and rules for AI agents and developers modifying or extending the `common_lib` project.

---

## 1. Naming Conventions

Follow idiomatic Rust naming conventions:

- **Variables, Functions, Macros**: Snake case (`snake_case`)
  - Examples: `check_single_instance`, `suggest_tags`, `raw_bytes`
- **Types, Structs, Enums, Traits**: Pascal case (`PascalCase`)
  - Examples: `SingleInstanceGuard`, `Error`, `DiffType`, `DiffPart`
- **Constants, Statics**: Screaming snake case (`SCREAMING_SNAKE_CASE`)
  - Example: `MAX_BUFFER_SIZE`
- **Files & Directories**:
  - Source code in snake case (`snake_case.rs`)
  - Documentation files in uppercase snake case (`DOC_NAME.md`)
    - Examples: `ARCHITECTURE.md`, `SPEC.md`
  - Multilingual documentation structure: Place under `docs/en/` and `docs/ja/` without language suffixes (`_JA`, etc.)
- **Test Functions**:
  - Snake case starting with `test_` describing target and behavior.
  - Examples: `test_acquire_single_instance`, `test_count_occurrences`

---

## 2. Error Handling Policy

Prioritize avoiding panics (`panic!`, `unwrap`). Always return errors via `Result` to allow caller handling.

- **Common Error Type**:
  - Use `crate::Error` enum and `crate::Result<T>` alias.
  - When introducing new error categories, add new variants to `Error` in `src/error.rs` and implement `Display` with descriptive error messages.
- **Platform Agnostic Errors**:
  - Handle Win32 API errors cleanly and convert them into common `Error` variants (e.g. `Error::MutexCreation`).

---

## 3. Component & Module Division Rules

Organize code based on cohesion and platform dependencies:

- **OS / Platform-dependent Logic**:
  - Place platform-specific code in `src/desktop.rs`.
  - Use `#[cfg(target_os = "windows")]` and feature flags like `#[cfg(feature = "windows_desktop")]`.
  - Provide fallback dummy structs and functions for non-Windows platforms or disabled feature builds.
- **Platform-agnostic Logic**:
  - Place text processing, string searching, and diff computation in `src/text.rs`.
- **Adding New Modules**:
  - When introducing new feature domains, create new module files under `src/` and re-export them in `src/lib.rs`.
- **Refactoring Threshold**:
  - If a source file (`.rs`) exceeds **1,000 lines**, AI agents must propose refactoring the code into smaller, focused submodules.

---

## 4. Automated Documentation & Sync Rules

When specifications or APIs change, synchronize both `docs/ja/` and `docs/en/` documentation.
*Note: When only Markdown (`*.md`) files are edited, automated Rust verification steps may be skipped.*

| Document                         | Role & Update Triggers                                                                                   |
| :------------------------------- | :------------------------------------------------------------------------------------------------------- |
| **CHANGELOG.md**                 | Release history (`docs/{ja,en}/CHANGELOG.md`). Record changes under Added / Fixed / Optimized / Removed. |
| **SPEC.md**                      | Functional specs, public APIs, module structure, supported OS, and dependency/feature changes.           |
| **DIAGRAM.md**                   | Module diagrams, single-instance sequences, and data-flow changes (Mermaid).                             |
| **README.md** / **README_JA.md** | Usage examples, module summary table, and runtime requirements (Rust/OS).                                |
| **FOOTPRINTS.md**                | Binary size, memory footprint, complexity notes, and release profile settings.                           |
| **ARCHITECTURE.md**              | System structure, technology stack, directory tree, and dependency changes.                              |
| **INSTRUCTIONS.md**              | Coding standards, conventions, and developer/AI agent workflow updates.                                  |
| **TODO.md**                      | Roadmap, implemented features (Done), active tasks (Todo), and backlog updates.                          |
| **TESTING.md**                   | Testing strategy, verification coverage, benchmark execution, and quality commands.                      |
| **RELEASE.md**                   | Versioning, tagging, build, and release workflow updates.                                                |
| **CONTRIBUTING.md**              | Contribution guidelines, pre-commit checks, and development workflow updates.                            |
| **SECURITY.md**                  | Security policy, single-instance considerations, and vulnerability reporting.                            |
| **EXAMPLES.md**                  | Code examples when adding new features or changing existing public APIs.                                 |
| **Rustdoc**                      | In-source `///` and `//!` doc comments whenever public signatures or behaviors change.                   |

---

## 5. Quality Assurance & Verification Process

- **Unit & Regression Tests**: Add or expand tests under `src/` whenever adding features or fixing core logic.
- **Local Pre-Verification**: Run the following commands and verify zero errors and zero warnings before reporting completion:
  1. `cargo test --all-features --all-targets` and `cargo test --all-features --doc` (all tests pass)
  2. `cargo clippy --all-features --all-targets -- -D warnings` (zero Clippy warnings)
  3. `cargo fmt --check` (formatting check)
  4. `cargo doc --all-features --no-deps --document-private-items` (zero Rustdoc warnings)
