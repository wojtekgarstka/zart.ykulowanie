# Document Import

## Goal
Import legal acts from various sources (HTML files, PDF files, plain text, ELI) and parse them into structured articles with detected cross-references.

## Current State
- **HTML import**: Works well with semantic markup (`.article`, `.article-content` classes)
- **Text import**: Basic fallback, extracts articles by `Art. N` pattern
- **PDF import**: Broken — lines split mid-sentence, headers/footers mixed in, no reading order
- **ELI import**: Fixed identifier normalization and endpoint selection, needs real-world validation

## Key Decisions
- **Text transformation over native viewing** — parse documents into structured text for cross-referencing, rather than viewing raw PDFs
- **Content-aware extraction** — prioritize semantic HTML selectors (`.article-content`) over raw text extraction
- **Label separation** — article labels are metadata, not content
- **Graceful fallback** — CSS selectors → text pattern matching → raw text

## Future Direction (Issue #3)
- Layout-aware PDF parsing (columns, headers, footers, reading order)
- OCR fallback for scanned documents
- Import preview/correction UI before finalizing
- Batch import support
