# Cross-Reference Engine

## Goal
Automatically detect and link references between articles within and across legal acts. When a user reads "art. 7" or "§ 5 ust. 2", they should be able to click and instantly see the referenced text.

## Current State
The regex-based engine detects common Polish legal citation patterns but has reliability issues. Critical bugs (byte/char offset mismatch, label-in-content) have been fixed. The engine still struggles with complex citation patterns.

## Key Decisions
- **Pattern-based detection** — regex patterns for `art. N`, `ust. N`, `pkt N`, `§ N`, `zob. art. N`, external act references
- **Char-based offsets** — offsets must be character-based (not byte-based) for correct frontend highlighting with Polish diacritics
- **Label exclusion** — article labels ("Art. N.") must not be part of searchable content to prevent self-references
- **Word boundaries** — patterns must not match inside words (e.g., "ust" inside "określają")
- **Dedup by overlap** — when patterns overlap, the most specific match wins

## Future Direction (Issue #2)
- Dedicated parsing module for Polish legal citations
- Support for citation ranges (art. 5–10), compound references (art. 7 i art. 8)
- Cross-act reference resolution with act identification
- Confidence scoring for detected references
- Consider BM25 or NLP approaches for ambiguous cases
