# Features Overview

This folder contains high-level descriptions of each major feature area in the application. Each document describes the **goal**, **current state**, and **key decisions** — not implementation details.

## Feature Areas

| Feature | Status | Document |
|---------|--------|----------|
| Cross-Reference Engine | Partially fixed, rewrite planned | [cross-reference-engine.md](cross-reference-engine.md) |
| Document Import | HTML works, PDF broken | [document-import.md](document-import.md) |
| Search | Needs rewrite | [search.md](search.md) |
| ELI Integration | Fixed, needs validation | [eli-integration.md](eli-integration.md) |
| User Experience (QoL) | Implemented | [user-experience.md](user-experience.md) |
| Native PDF Viewer | Future consideration | [pdf-viewer.md](pdf-viewer.md) |
| CI/CD & Releases | Implemented | [ci-cd.md](ci-cd.md) |

## Priority Order

1. **Cross-Reference Engine** — core value proposition, currently unreliable
2. **Document Import (PDF)** — most real-world documents are PDFs
3. **Search** — essential for navigation in large acts
4. **ELI Integration** — convenience feature, lower priority
5. **Native PDF Viewer** — nice-to-have, not critical
