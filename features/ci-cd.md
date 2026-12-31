# CI/CD & Releases

## Goal
Automate building, testing, and distributing the application so users can download ready-to-install packages without compiling from source.

## Current State (Implemented)
- **CI workflow** — runs on every push/PR: Rust tests, TypeScript check, Linux + macOS compile
- **Release workflow** — triggered by version tags (`v*`): builds `.dmg` (macOS), `.deb` + `.AppImage` (Linux), publishes to GitHub Releases
- **App icons** — generated scales-of-justice icon in all required sizes
- **MIT License** — open source under MIT

## Key Decisions
- **GitHub Actions** — native integration, no external CI service
- **Tag-triggered releases** — push a tag to trigger a release build
- **tauri-action** — official Tauri GitHub Action handles build + release upload
- **Cross-platform matrix** — parallel builds for Linux and macOS
- **Draft PRs** — changes are reviewed before merging to main

## Release Process
1. Merge changes to `main`
2. Tag the release: `git tag v0.2.0 && git push origin v0.2.0`
3. GitHub Actions builds and publishes automatically
4. Users download from Releases page
