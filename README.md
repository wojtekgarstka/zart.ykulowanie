# Polish Law Viewer

A cross-platform desktop application (Linux & macOS) for reading Polish legal documents with intelligent cross-referencing between articles.

## Features

### Core
- **Import legal acts** from HTML, PDF, or plain text files
- **Fetch from ELI** (eli.gov.pl) — the official Polish legal acts API
- **Automatic cross-reference detection** — detects references like `art. 123`, `art. 5 ust. 2`, `§ 10`, `ust. 3 pkt 1`, `zob. art. 7`, and references to other acts
- **Clickable references** — click any detected reference to see the target article
- **Two display modes** (toggleable):
  - **Popup/Bubble** — target article appears in an overlay
  - **Side-by-side** — target article appears in a split panel
- **Local SQLite storage** — all documents stored locally, works offline
- **Dark/light/system theme** and adjustable font size

### Quality of Life
- **🔖 Bookmarks** — save important articles, accessible from the sidebar
- **🕘 Reading history** — recently viewed acts and articles
- **← → Navigation** — browser-style back/forward through referenced articles (Alt+←/→)
- **🔍 In-document search** — Ctrl+F to search within the current act with highlighted snippets
- **📋 Copy article** — hover over any article and click to copy its text
- **🔗 Reference count badges** — see how many cross-references each article contains
- **💡 Hover previews** — hover over a reference to see a tooltip with the target article
- **📚 Sidebar tabs** — switch between Acts, Bookmarks, and History
- **◀ Collapsible sidebar** — Ctrl+B to toggle for more reading space
- **🎬 Demo document** — one-click load of a sample Polish parliamentary act with 15 articles and 20+ cross-references
- **♻️ Session restore** — app reopens with your last viewed document
- **⌨️ Keyboard shortcuts** — full list in Settings

### Keyboard Shortcuts
| Shortcut | Action |
|----------|--------|
| `Ctrl+F` | Search in document |
| `Ctrl+K` | Focus act search |
| `Ctrl+B` | Toggle sidebar |
| `Alt+←` | Navigate back |
| `Alt+→` | Navigate forward |
| `Esc` | Close overlay/panel |

## Quick Start with Demo

1. Launch the app
2. Click **🎬 Demo** (or **Load Demo Document** on the empty state)
3. A sample act "Ustawa o wykonywaniu mandatu posła i senatora" loads with 15 articles
4. Click any <span style="color: #2563eb; text-decoration: underline;">highlighted reference</span> (e.g., `art. 7`, `art. 4 ust. 2`) to navigate
5. Hover over references to see previews
6. Try **Ctrl+F** to search, **🔖** to bookmark articles

## Testing

```bash
# Run Rust test suite (24 tests: parser, reference detection, demo validation)
cd src-tauri && cargo test

# TypeScript type check
npx tsc --noEmit

# Frontend production build
npm run build
```

## Tech Stack

- **Backend**: Rust + Tauri 2.x
- **Frontend**: TypeScript + Vite (vanilla, no framework)
- **Database**: SQLite (via rusqlite)
- **PDF parsing**: pdf-extract
- **HTML parsing**: scraper

## Development

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- [Node.js](https://nodejs.org/) (v20+)
- System dependencies for Tauri:
  - **Linux**: `webkit2gtk-4.1`, `libappindicator3`, `librsvg2-dev`, `patchelf`
  - **macOS**: Xcode Command Line Tools

### Setup

```bash
npm install
npm run tauri dev
```

### Build

```bash
npm run tauri build
```

## Project Structure

```
polish-law-viewer/
├── demo/
│   └── regulamin_sejmu_demo.html  # Sample Polish legal act for testing
├── src-tauri/           # Rust backend
│   ├── src/
│   │   ├── main.rs      # Entry point
│   │   ├── lib.rs       # Tauri setup
│   │   ├── models.rs    # Data models
│   │   ├── db.rs        # SQLite database layer
│   │   ├── parser.rs    # HTML/PDF/text parsing
│   │   ├── references.rs # Cross-reference detection engine
│   │   ├── eli.rs       # ELI API client
│   │   ├── commands.rs  # Tauri IPC commands
│   │   └── tests.rs     # Test suite (24 tests)
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/                 # TypeScript frontend
│   ├── main.ts          # App logic (navigation, bookmarks, search, etc.)
│   ├── api.ts           # Tauri IPC wrappers
│   ├── types.ts         # TypeScript interfaces
│   └── style.css        # Styles
├── index.html
├── package.json
└── vite.config.ts
```

## License

MIT
