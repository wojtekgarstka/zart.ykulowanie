# Search

## Goal
Fast, accurate full-text search within the current document and across all imported acts. Users should find any phrase and jump directly to it.

## Current State
Basic SQL `LIKE` search exists but has issues:
- May search different text than what's displayed
- No ranking — results are in document order, not relevance order
- No fuzzy matching for Polish diacritics
- No match highlighting in the document view

## Key Decisions
- **Search index must match displayed text** — what you see is what you search
- **In-document search** (Ctrl+F) for current act, global search for all acts

## Future Direction (Issue #5)
- BM25 or similar relevance ranking
- Fuzzy matching for Polish diacritics ("zazolkc" finds "zażółć")
- Match highlighting with jump-to-result
- Search within specific article ranges
- Search history and saved searches
