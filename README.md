# ⚖️ Polish Law Viewer

A desktop app for reading Polish legal documents with **clickable cross-references**. Click any reference (e.g., `art. 123`, `§ 5`) and instantly see the target article — in a popup or side-by-side.

**Available for macOS and Linux.** Free and open source (MIT License).

---

## 📥 Download & Install (No coding required)

### macOS

1. Go to **[Releases](../../releases)** and download the latest `.dmg` file
2. Open the `.dmg` file
3. Drag **Polish Law Viewer** to your **Applications** folder
4. Open the app from Applications
   - If macOS says the app is from an "unidentified developer": right-click the app → **Open** → click **Open** again

### Linux (Ubuntu / Debian / Mint)

1. Go to **[Releases](../../releases)** and download the latest `.deb` file
2. Double-click the `.deb` file → click **Install**
   - Or run: `sudo dpkg -i polish-law-viewer*.deb`
3. Find **Polish Law Viewer** in your applications menu

### Linux (Any distribution — AppImage)

1. Go to **[Releases](../../releases)** and download the latest `.AppImage` file
2. Right-click the file → **Properties** → **Permissions** → check **Allow executing file as program**
   - Or run: `chmod +x Polish.Law.Viewer*.AppImage`
3. Double-click the AppImage to run

---

## 🚀 Quick Start

1. **Launch the app**
2. Click **🎬 Demo** to load a sample document (15 articles, 20+ cross-references)
3. **Click any <span style="color: #2563eb;">blue underlined reference</span>** to see the target article
4. **Hover** over references to preview them
5. Use **Ctrl+F** to search within the document

### Loading your own documents

- **📂 Import** — select an HTML, PDF, or TXT file of a Polish legal act
- **🌐 ELI** — fetch directly from [eli.gov.pl](https://eli.gov.pl) using an ELI identifier

---

## ✨ Features

### Reading & Navigation
- **Clickable cross-references** — `art. 123`, `art. 5 ust. 2`, `§ 10`, `ust. 3 pkt 1`, `zob. art. 7`
- **Popup or side-by-side** view for referenced articles (toggle anytime)
- **Back/forward navigation** — browser-style history (Alt+←/→)
- **Hover previews** — see the target article without clicking
- **Reference count badges** — see how connected each article is

### Organization
- **🔖 Bookmarks** — save important articles
- **🕘 Reading history** — pick up where you left off
- **🔍 In-document search** — Ctrl+F with highlighted results
- **📋 Copy article** — one click to copy text
- **📚 Sidebar tabs** — Acts / Bookmarks / History

### Customization
- **Dark / Light / System** theme
- **Adjustable font size**
- **Collapsible sidebar** (Ctrl+B)
- **Session restore** — reopens your last document

### Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Ctrl+F` | Search in document |
| `Ctrl+K` | Focus act search |
| `Ctrl+B` | Toggle sidebar |
| `Alt+←` | Navigate back |
| `Alt+→` | Navigate forward |
| `Esc` | Close overlay/panel |

---

## 🛠️ Building from Source (For Developers)

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- [Node.js](https://nodejs.org/) (v20+)

**Linux (Ubuntu/Debian):**
```bash
sudo apt install -y libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libgtk-3-dev pkg-config build-essential libssl-dev
```

**macOS:**
```bash
xcode-select --install
```

### Build & Run

```bash
git clone https://github.com/wojtekgarstka/zart.ykulowanie.git
cd zart.ykulowanie
npm install
npm run tauri dev    # Development mode
npm run tauri build  # Production build
```

### Run Tests

```bash
cd src-tauri && cargo test   # 24 tests
npx tsc --noEmit             # TypeScript check
```

### Create a Release

Push a tag to trigger the GitHub Actions release workflow:

```bash
git tag v0.2.0
git push origin v0.2.0
```

Or trigger manually from the **Actions** tab → **Release** → **Run workflow**.

---

## 📁 Project Structure

```
zart.ykulowanie/
├── .github/workflows/
│   └── release.yml              # CI/CD: builds & publishes releases
├── demo/
│   └── regulamin_sejmu_demo.html # Sample Polish legal act (15 articles)
├── src-tauri/                   # Rust backend (Tauri)
│   ├── src/
│   │   ├── main.rs              # Entry point
│   │   ├── lib.rs               # Tauri setup & command registration
│   │   ├── models.rs            # Data models
│   │   ├── db.rs                # SQLite database layer
│   │   ├── parser.rs            # HTML/PDF/text parsing
│   │   ├── references.rs        # Cross-reference detection engine
│   │   ├── eli.rs               # ELI API client
│   │   ├── commands.rs          # Tauri IPC commands
│   │   └── tests.rs             # Test suite (24 tests)
│   ├── icons/                   # App icons (PNG + ICNS)
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/                         # TypeScript frontend
│   ├── main.ts                  # App logic
│   ├── api.ts                   # Tauri IPC wrappers
│   ├── types.ts                 # TypeScript interfaces
│   └── style.css                # Styles
├── index.html
├── LICENSE                      # MIT License
├── package.json
└── vite.config.ts
```

---

## 📄 License

[MIT License](LICENSE) — Copyright (c) 2025 wojtekgarstka

Free to use, modify, and distribute. See [LICENSE](LICENSE) for details.
