# ELI Integration

## Goal
Fetch legal acts directly from eli.gov.pl (the official Polish legal acts database) without manual file download.

## Current State
Basic integration exists but was returning JSON metadata instead of act text. Fixed to:
- Normalize identifiers (`DU 2023-123` → `DU/2023/123`)
- Try `/ogl/pol/html` endpoint for actual act text
- Skip JSON/JSON-LD metadata responses
- Follow redirects

**Needs real-world validation** — the ELI API structure may differ from assumptions.

## Key Decisions
- **ELI identifier as primary key** — use the official ELI format for act identification
- **HTML preferred over PDF** — HTML preserves structure better for parsing
- **Metadata rejection** — explicitly detect and skip JSON responses that aren't act text
- **User-friendly identifiers** — accept flexible input formats, normalize internally

## Open Questions
- What is the exact ELI URL pattern for act full text?
- Does ELI offer a proper REST API or only linked-data endpoints?
- How to handle acts that only have PDF (no HTML) versions?
