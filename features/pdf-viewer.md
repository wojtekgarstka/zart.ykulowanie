# Native PDF Viewer

## Goal
Offer an alternative viewing mode that shows the original PDF layout alongside (or instead of) the transformed text view.

## Current State
Not implemented. The application currently only offers transformed text view.

## Key Decisions
- **Lower priority** — text transformation is preferred for cross-referencing; PDF view is a complement, not a replacement
- **Toggle between views** — users should switch between "transformed" and "original" modes
- **Synced positioning** — scrolling in one view should sync to the other

## Future Direction (Issue #4)
- Embed PDF rendering (pdf.js or native webview)
- Overlay cross-reference highlights on PDF text
- Side-by-side or tabbed view switching
- Annotation support on original PDF

## Open Questions
- Which PDF rendering engine? (pdf.js, native, other)
- How to map text offsets between PDF and transformed view?
- Performance implications for large documents?
