# Polish Law Viewer

A cross-platform desktop application (Linux & macOS) for reading Polish legal documents with intelligent cross-referencing between articles.

## Features

- **Import legal acts** from HTML, PDF, or plain text files
- **Fetch from ELI** (eli.gov.pl) — the official Polish legal acts API
- **Automatic cross-reference detection** — detects references like `art. 123`, `art. 5 ust. 2`, `§ 10`, `ust. 3 pkt 1`, `zob. art. 7`, and references to other acts
- **Clickable references** — click any detected reference to see the target article
- **Two display modes** (toggleable):
  - **Popup/Bubble** — target article appears in an overlay
  - **Side-by-side** — target article appears in a split panel
- **Local SQLite storage** — all documents stored locally, works offline
- **Dark/light theme** and adjustable font size
- **Full-text search** across your document library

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
  - **Linux**: `webkit2gtk`, `libappindicator3`, `librsvg2-dev`, `patchelf`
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

## Usage

1. **Import a document**: Click "📂 Import File" and select an HTML, PDF, or TXT file containing a Polish legal act.
2. **Browse articles**: The document is parsed into articles, displayed in the main panel.
3. **Click references**: Any detected cross-reference (e.g., "art. 123") is highlighted and clickable.
4. **View referenced article**: Depending on your settings, the target appears in a popup or side panel.
5. **Toggle mode**: Use the 👁️/↔️ button in the header to switch between popup and split view.

## Project Structure

```
polish-law-viewer/
├── src-tauri/           # Rust backend
│   ├── src/
│   │   ├── main.rs      # Entry point
│   │   ├── lib.rs       # Tauri setup
│   │   ├── models.rs    # Data models
│   │   ├── db.rs        # SQLite database layer
│   │   ├── parser.rs    # HTML/PDF/text parsing
│   │   ├── references.rs # Cross-reference detection engine
│   │   ├── eli.rs       # ELI API client
│   │   └── commands.rs  # Tauri IPC commands
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/                 # TypeScript frontend
│   ├── main.ts          # App logic
│   ├── api.ts           # Tauri IPC wrappers
│   ├── types.ts         # TypeScript interfaces
│   └── style.css        # Styles
├── index.html
├── package.json
└── vite.config.ts
```

## License

MIT
