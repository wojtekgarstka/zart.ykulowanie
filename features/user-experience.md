# User Experience (QoL Features)

## Goal
Make the application pleasant and efficient for daily use — reduce friction, support power users, and feel like a modern desktop app.

## Current State (Implemented)
- **Bookmarks** — save important articles for quick access
- **Reading history** — recently viewed acts and articles
- **Navigation history** — back/forward through referenced articles (Alt+←/→)
- **In-document search** — Ctrl+F overlay with results
- **Copy article** — one-click clipboard copy
- **Reference count badges** — see connectivity at a glance
- **Hover previews** — tooltip with target article on reference hover
- **Collapsible sidebar** — Ctrl+B, with floating expand button
- **Session restore** — reopens last viewed document
- **Rename acts** — inline editing in sidebar
- **Loading indicators** — visual feedback during async operations
- **Keyboard shortcuts** — Ctrl+F, Ctrl+K, Ctrl+B, Alt+arrows, Esc
- **Dark/light/system theme** — follows OS preference
- **Adjustable font size**

## Key Decisions
- **Sidebar tabs** — Acts / Bookmarks / History in one panel, not separate windows
- **Keyboard-first** — all common actions have shortcuts
- **Non-modal feedback** — toasts instead of dialogs for status messages
- **Persistent state** — sidebar collapse, theme, and last document survive restarts
- **Hover over click** — previews on hover reduce navigation friction
