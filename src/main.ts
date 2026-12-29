import "./style.css";
import * as api from "./api";
import type {
  ActWithArticles,
  AppSettings,
  Article,
  BookmarkWithArticle,
  CrossReference,
  LegalAct,
  NavEntry,
  ReadingHistoryEntry,
  ReferenceTarget,
  SearchResult,
} from "./types";

interface AppState {
  acts: LegalAct[];
  currentAct: ActWithArticles | null;
  settings: AppSettings;
  searchQuery: string;
  articleRefs: Map<string, CrossReference[]>;
  bookmarks: BookmarkWithArticle[];
  readingHistory: ReadingHistoryEntry[];
  bookmarkedIds: Set<string>;
  navHistory: NavEntry[];
  navIndex: number;
  sidebarCollapsed: boolean;
  activeTab: string;
  searchResults: SearchResult[];
  searchIndex: number;
}

const state: AppState = {
  acts: [],
  currentAct: null,
  settings: {
    reference_mode: "popup",
    theme: "light",
    font_size: 16,
  },
  searchQuery: "",
  articleRefs: new Map(),
  bookmarks: [],
  readingHistory: [],
  bookmarkedIds: new Set(),
  navHistory: [],
  navIndex: -1,
  sidebarCollapsed: false,
  activeTab: "acts",
  searchResults: [],
  searchIndex: -1,
};

function $(selector: string): HTMLElement {
  const el = document.querySelector(selector);
  if (!el) throw new Error(`Element not found: ${selector}`);
  return el as HTMLElement;
}

function showToast(message: string, type: "success" | "error" = "success") {
  const container = $("#toast-container");
  const toast = document.createElement("div");
  toast.className = `toast ${type}`;
  toast.textContent = message;
  container.appendChild(toast);
  setTimeout(() => toast.remove(), 4000);
}

function applySettings() {
  const theme = state.settings.theme === "system"
    ? (window.matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light")
    : state.settings.theme;
  document.documentElement.setAttribute("data-theme", theme);
  document.documentElement.style.setProperty(
    "--font-size-base",
    `${state.settings.font_size}px`,
  );
  const modeBtn = $("#btn-toggle-mode");
  if (modeBtn) {
    modeBtn.textContent =
      state.settings.reference_mode === "popup" ? "👁️ Popup" : "↔️ Split";
  }
}

async function loadSettings() {
  try {
    state.settings = await api.getSettings();
    applySettings();
  } catch (e) {
    console.error("Failed to load settings:", e);
  }
}

async function loadActs() {
  try {
    state.acts = await api.listActs();
    renderActsList();
  } catch (e) {
    showToast(`Failed to load acts: ${e}`, "error");
  }
}

async function loadBookmarks() {
  try {
    state.bookmarks = await api.listBookmarks();
    state.bookmarkedIds = new Set(state.bookmarks.map((b) => b.bookmark.article_id));
    renderBookmarksList();
  } catch (e) {
    console.error("Failed to load bookmarks:", e);
  }
}

async function loadReadingHistory() {
  try {
    state.readingHistory = await api.getReadingHistory(30);
    renderHistoryList();
  } catch (e) {
    console.error("Failed to load history:", e);
  }
}

function renderActsList() {
  const container = $("#acts-list");
  container.innerHTML = "";

  const filtered = state.acts.filter((act) =>
    act.title.toLowerCase().includes(state.searchQuery.toLowerCase()),
  );

  if (filtered.length === 0) {
    container.innerHTML =
      '<div style="padding: 20px; text-align: center; color: var(--text-muted); font-size: 13px;">No acts found</div>';
    return;
  }

  for (const act of filtered) {
    const item = document.createElement("div");
    item.className = "act-item";
    if (state.currentAct?.act.id === act.id) {
      item.classList.add("active");
    }

    const title = document.createElement("div");
    title.className = "act-item-title";
    title.textContent = act.title;

    const meta = document.createElement("div");
    meta.className = "act-item-meta";
    const parts: string[] = [];
    if (act.act_type) parts.push(act.act_type);
    if (act.year) parts.push(String(act.year));
    if (act.position) parts.push(`poz. ${act.position}`);
    meta.textContent = parts.join(" • ");

    const actions = document.createElement("div");
    actions.className = "act-item-actions";

    const renameBtn = document.createElement("button");
    renameBtn.className = "icon-btn";
    renameBtn.textContent = "✏️";
    renameBtn.title = "Rename";
    renameBtn.style.fontSize = "12px";
    renameBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      startRenameAct(item, act);
    });
    actions.appendChild(renameBtn);

    item.appendChild(title);
    item.appendChild(meta);
    item.appendChild(actions);
    item.addEventListener("click", () => selectAct(act.id));
    container.appendChild(item);
  }
}

function startRenameAct(item: HTMLElement, act: LegalAct) {
  const titleEl = item.querySelector(".act-item-title") as HTMLElement;
  if (!titleEl) return;

  const input = document.createElement("input");
  input.className = "act-item-rename-input";
  input.value = act.title;
  titleEl.replaceWith(input);
  input.focus();
  input.select();

  const finish = async (save: boolean) => {
    if (save && input.value.trim() && input.value.trim() !== act.title) {
      try {
        await api.renameAct(act.id, input.value.trim());
        act.title = input.value.trim();
        showToast("Renamed");
        if (state.currentAct?.act.id === act.id) {
          $("#act-title").textContent = act.title;
        }
      } catch (e) {
        showToast(`Rename failed: ${e}`, "error");
      }
    }
    renderActsList();
  };

  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter") { e.preventDefault(); finish(true); }
    if (e.key === "Escape") { e.preventDefault(); finish(false); }
  });
  input.addEventListener("blur", () => finish(true));
  input.addEventListener("click", (e) => e.stopPropagation());
}

function renderBookmarksList() {
  const container = $("#bookmarks-list");
  container.innerHTML = "";

  if (state.bookmarks.length === 0) {
    container.innerHTML =
      '<div style="padding: 20px; text-align: center; color: var(--text-muted); font-size: 13px;">No bookmarks yet.<br>Hover over an article and click 🔖 to add one.</div>';
    return;
  }

  for (const bm of state.bookmarks) {
    const item = document.createElement("div");
    item.className = "act-item bookmark-item";

    const title = document.createElement("div");
    title.className = "act-item-title";
    title.textContent = `${bm.article_label} — ${bm.act_title}`;

    const snippet = document.createElement("div");
    snippet.className = "act-item-snippet";
    snippet.textContent = bm.article_content;

    const removeBtn = document.createElement("button");
    removeBtn.className = "icon-btn bookmark-remove";
    removeBtn.textContent = "✕";
    removeBtn.title = "Remove bookmark";
    removeBtn.addEventListener("click", async (e) => {
      e.stopPropagation();
      await toggleBookmark(bm.bookmark.article_id, bm.bookmark.act_id);
    });

    item.appendChild(title);
    item.appendChild(snippet);
    item.appendChild(removeBtn);
    item.addEventListener("click", () => {
      selectAct(bm.bookmark.act_id).then(() => {
        scrollToArticle(bm.bookmark.article_id);
      });
    });
    container.appendChild(item);
  }
}

function renderHistoryList() {
  const container = $("#history-list");
  container.innerHTML = "";

  if (state.readingHistory.length === 0) {
    container.innerHTML =
      '<div style="padding: 20px; text-align: center; color: var(--text-muted); font-size: 13px;">No reading history yet.</div>';
    return;
  }

  const seen = new Set<string>();
  for (const entry of state.readingHistory) {
    const key = entry.act_id + (entry.article_id || "");
    if (seen.has(key)) continue;
    seen.add(key);

    const item = document.createElement("div");
    item.className = "act-item";

    const title = document.createElement("div");
    title.className = "act-item-title";
    title.textContent = entry.article_label
      ? `${entry.article_label} — ${entry.act_title}`
      : entry.act_title;

    const meta = document.createElement("div");
    meta.className = "act-item-meta";
    const date = new Date(entry.viewed_at);
    meta.textContent = date.toLocaleDateString() + " " + date.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });

    item.appendChild(title);
    item.appendChild(meta);
    item.addEventListener("click", () => {
      selectAct(entry.act_id).then(() => {
        if (entry.article_id) scrollToArticle(entry.article_id);
      });
    });
    container.appendChild(item);
  }
}

function switchTab(tab: string) {
  state.activeTab = tab;
  document.querySelectorAll(".sidebar-tab").forEach((el) => {
    el.classList.toggle("active", (el as HTMLElement).dataset.tab === tab);
  });
  document.querySelectorAll(".tab-content").forEach((el) => {
    el.classList.toggle("active", el.id === `tab-${tab}`);
  });
  if (tab === "bookmarks") loadBookmarks();
  if (tab === "history") loadReadingHistory();
}

async function selectAct(actId: string, addToNav = true) {
  try {
    const actData = await api.getAct(actId);
    state.currentAct = actData;
    state.articleRefs.clear();

    for (const article of actData.articles) {
      const [, refs] = await api.getArticle(article.id);
      if (refs.length > 0) {
        state.articleRefs.set(article.id, refs);
      }
    }

    await api.addReadingHistory(actId);

    $("#empty-state").style.display = "none";
    $("#viewer-container").style.display = "flex";
    $("#act-title").textContent = actData.act.title;

    renderDocument();
    renderActsList();
    closeReferencePanel();
    updateNavButtons();

    if (addToNav) {
      pushNavHistory({ actId, articleId: null, label: actData.act.title });
    }

    loadReadingHistory();
  } catch (e) {
    showToast(`Failed to load act: ${e}`, "error");
  }
}

function pushNavHistory(entry: NavEntry) {
  state.navHistory = state.navHistory.slice(0, state.navIndex + 1);
  state.navHistory.push(entry);
  state.navIndex = state.navHistory.length - 1;
  updateNavButtons();
}

function updateNavButtons() {
  const backBtn = $("#btn-nav-back") as HTMLButtonElement;
  const fwdBtn = $("#btn-nav-forward") as HTMLButtonElement;
  backBtn.disabled = state.navIndex <= 0;
  fwdBtn.disabled = state.navIndex >= state.navHistory.length - 1;
}

async function navigateBack() {
  if (state.navIndex <= 0) return;
  state.navIndex--;
  const entry = state.navHistory[state.navIndex];
  await selectAct(entry.actId, false);
  if (entry.articleId) scrollToArticle(entry.articleId);
  updateNavButtons();
}

async function navigateForward() {
  if (state.navIndex >= state.navHistory.length - 1) return;
  state.navIndex++;
  const entry = state.navHistory[state.navIndex];
  await selectAct(entry.actId, false);
  if (entry.articleId) scrollToArticle(entry.articleId);
  updateNavButtons();
}

function scrollToArticle(articleId: string) {
  const el = document.getElementById(`article-${articleId}`);
  if (el) {
    el.scrollIntoView({ behavior: "smooth", block: "start" });
    el.classList.add("highlighted");
    setTimeout(() => el.classList.remove("highlighted"), 2000);
  }
}

function renderDocument() {
  if (!state.currentAct) return;

  const panel = $("#document-panel");
  panel.innerHTML = "";
  panel.className = "document-panel";

  if (state.settings.reference_mode === "split") {
    panel.classList.add("split-view");
  }

  for (const article of state.currentAct.articles) {
    const refs = state.articleRefs.get(article.id) || [];
    const articleEl = renderArticle(article, refs);
    panel.appendChild(articleEl);
  }
}

function renderArticle(article: Article, refs: CrossReference[]): HTMLElement {
  const articleEl = document.createElement("div");
  articleEl.className = "article";
  articleEl.id = `article-${article.id}`;

  const header = document.createElement("div");
  header.className = "article-header";

  const label = document.createElement("span");
  label.className = "article-label";
  label.textContent = article.label;
  header.appendChild(label);

  if (refs.length > 0) {
    const badge = document.createElement("span");
    badge.className = "ref-count-badge";
    badge.textContent = `🔗 ${refs.length}`;
    badge.title = `${refs.length} cross-reference${refs.length !== 1 ? "s" : ""} in this article`;
    header.appendChild(badge);
  }

  const actions = document.createElement("div");
  actions.className = "article-actions";

  const bookmarkBtn = document.createElement("button");
  bookmarkBtn.className = "article-action-btn";
  const isBm = state.bookmarkedIds.has(article.id);
  bookmarkBtn.textContent = isBm ? "🔖" : "📑";
  bookmarkBtn.classList.toggle("bookmarked", isBm);
  bookmarkBtn.title = isBm ? "Remove bookmark" : "Add bookmark";
  bookmarkBtn.addEventListener("click", () => toggleBookmark(article.id, article.act_id));
  actions.appendChild(bookmarkBtn);

  const copyBtn = document.createElement("button");
  copyBtn.className = "article-action-btn";
  copyBtn.textContent = "📋";
  copyBtn.title = "Copy article text";
  copyBtn.addEventListener("click", () => copyArticle(article));
  actions.appendChild(copyBtn);

  header.appendChild(actions);
  articleEl.appendChild(header);

  const content = document.createElement("div");
  content.className = "article-content";

  if (refs.length === 0) {
    content.textContent = article.content;
  } else {
    content.innerHTML = linkifyReferences(article.content, refs, article.act_id);
  }

  articleEl.appendChild(content);
  return articleEl;
}

async function toggleBookmark(articleId: string, actId: string) {
  try {
    if (state.bookmarkedIds.has(articleId)) {
      await api.removeBookmark(articleId);
      state.bookmarkedIds.delete(articleId);
      showToast("Bookmark removed");
    } else {
      await api.addBookmark(articleId, actId);
      state.bookmarkedIds.add(articleId);
      showToast("Bookmark added");
    }
    await loadBookmarks();
    if (state.currentAct) renderDocument();
  } catch (e) {
    showToast(`Bookmark failed: ${e}`, "error");
  }
}

function copyArticle(article: Article) {
  const text = `${article.label}\n\n${article.content}`;
  navigator.clipboard.writeText(text).then(() => {
    showToast(`Copied ${article.label} to clipboard`);
  }).catch(() => {
    showToast("Failed to copy", "error");
  });
}

function linkifyReferences(
  text: string,
  refs: CrossReference[],
  sourceActId: string,
): string {
  if (refs.length === 0) return escapeHtml(text);

  const sorted = [...refs].sort((a, b) => a.start_offset - b.start_offset);
  let result = "";
  let lastIndex = 0;

  for (const ref of sorted) {
    if (ref.start_offset < lastIndex) continue;

    result += escapeHtml(text.slice(lastIndex, ref.start_offset));

    const refText = escapeHtml(text.slice(ref.start_offset, ref.end_offset));
    const isExternal = ref.ref_type === "external_act" || ref.ref_type === "code";
    const cls = isExternal ? "ref-link external" : "ref-link";

    const dataAttrs = [
      `data-ref-id="${ref.id}"`,
      `data-source-act="${sourceActId}"`,
      `data-target-act="${ref.target_act_id || ""}"`,
      `data-target-article="${ref.target_article_number || ""}"`,
      `data-target-paragraph="${ref.target_paragraph || ""}"`,
      `data-ref-type="${ref.ref_type}"`,
    ].join(" ");

    result += `<span class="${cls}" ${dataAttrs}>${refText}</span>`;
    lastIndex = ref.end_offset;
  }

  result += escapeHtml(text.slice(lastIndex));
  return result;
}

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#039;")
    .replace(/\n/g, "<br>");
}

async function handleReferenceClick(target: HTMLElement) {
  const sourceActId = target.dataset.sourceAct || "";
  const targetActId = target.dataset.targetAct || null;
  const targetArticle = target.dataset.targetArticle || null;
  const refType = target.dataset.refType || "";

  if (refType === "external_act" || refType === "code") {
    showToast(
      `External reference: ${target.textContent}. Import the referenced act to enable navigation.`,
    );
    return;
  }

  try {
    const resolved = await api.resolveReference(
      targetActId,
      targetArticle,
      sourceActId,
    );

    if (!resolved) {
      showToast("Referenced article not found in library", "error");
      return;
    }

    if (resolved.article) {
      pushNavHistory({
        actId: resolved.act.id,
        articleId: resolved.article.id,
        label: `${resolved.article.label} — ${resolved.act.title}`,
      });
      await api.addReadingHistory(resolved.act.id, resolved.article.id);
    }

    if (state.settings.reference_mode === "popup") {
      showReferencePopup(resolved);
    } else {
      showReferencePanel(resolved);
    }
  } catch (e) {
    showToast(`Failed to resolve reference: ${e}`, "error");
  }
}

function showReferencePopup(target: ReferenceTarget) {
  const overlay = $("#popup-overlay");
  const title = $("#popup-title");
  const body = $("#popup-body");

  title.textContent = target.act.title;
  body.innerHTML = "";

  if (target.article) {
    const articleEl = renderArticle(target.article, []);
    body.appendChild(articleEl);
  } else {
    body.innerHTML =
      '<p style="color: var(--text-muted);">Article not found in this act.</p>';
  }

  overlay.style.display = "flex";
}

function closePopup() {
  $("#popup-overlay").style.display = "none";
}

function showReferencePanel(target: ReferenceTarget) {
  const panel = $("#reference-panel");
  const docPanel = $("#document-panel");

  panel.innerHTML = "";
  panel.style.display = "block";
  docPanel.classList.add("split-view");

  const header = document.createElement("div");
  header.className = "panel-header";
  header.textContent = target.act.title;

  const closeBtn = document.createElement("button");
  closeBtn.className = "icon-btn close-panel-btn";
  closeBtn.textContent = "✕";
  closeBtn.addEventListener("click", closeReferencePanel);
  header.appendChild(closeBtn);

  panel.appendChild(header);

  if (target.article) {
    const articleEl = renderArticle(target.article, []);
    panel.appendChild(articleEl);

    setTimeout(() => {
      articleEl.scrollIntoView({ behavior: "smooth", block: "start" });
    }, 50);
  } else {
    const msg = document.createElement("p");
    msg.style.color = "var(--text-muted)";
    msg.textContent = "Article not found in this act.";
    panel.appendChild(msg);
  }
}

function closeReferencePanel() {
  const panel = $("#reference-panel");
  const docPanel = $("#document-panel");
  panel.style.display = "none";
  panel.innerHTML = "";
  docPanel.classList.remove("split-view");
}

// --- Reference hover tooltip ---

let tooltipTimeout: ReturnType<typeof setTimeout> | null = null;

async function showRefTooltip(target: HTMLElement, x: number, y: number) {
  const sourceActId = target.dataset.sourceAct || "";
  const targetActId = target.dataset.targetAct || null;
  const targetArticle = target.dataset.targetArticle || null;
  const refType = target.dataset.refType || "";

  if (refType === "external_act" || refType === "code") return;

  const tooltip = $("#ref-tooltip");
  tooltip.innerHTML = '<div class="ref-tooltip-content">Loading...</div>';
  tooltip.style.display = "block";
  positionTooltip(tooltip, x, y);

  try {
    const resolved = await api.resolveReference(targetActId, targetArticle, sourceActId);
    if (!resolved || !resolved.article) {
      tooltip.innerHTML = '<div class="ref-tooltip-content" style="color: var(--text-muted);">Article not found in library</div>';
      return;
    }

    const preview = resolved.article.content.slice(0, 300);
    tooltip.innerHTML = `
      <div class="ref-tooltip-title">${escapeHtml(resolved.article.label)} — ${escapeHtml(resolved.act.title)}</div>
      <div class="ref-tooltip-content">${escapeHtml(preview)}${resolved.article.content.length > 300 ? "..." : ""}</div>
      <div class="ref-tooltip-hint">Click to open</div>
    `;
  } catch {
    tooltip.style.display = "none";
  }
}

function positionTooltip(tooltip: HTMLElement, x: number, y: number) {
  const rect = tooltip.getBoundingClientRect();
  const padding = 12;
  let left = x + 16;
  let top = y + 16;

  if (left + rect.width > window.innerWidth - padding) {
    left = x - rect.width - 16;
  }
  if (top + rect.height > window.innerHeight - padding) {
    top = y - rect.height - 16;
  }

  tooltip.style.left = `${Math.max(padding, left)}px`;
  tooltip.style.top = `${Math.max(padding, top)}px`;
}

function hideRefTooltip() {
  if (tooltipTimeout) {
    clearTimeout(tooltipTimeout);
    tooltipTimeout = null;
  }
  $("#ref-tooltip").style.display = "none";
}

// --- In-document search ---

function openSearchOverlay() {
  if (!state.currentAct) {
    showToast("Open a document first", "error");
    return;
  }
  $("#search-overlay").style.display = "flex";
  const input = $("#search-document-input") as HTMLInputElement;
  input.value = "";
  input.focus();
  $("#search-results").innerHTML = "";
  $("#search-results-count").textContent = "";
  state.searchResults = [];
  state.searchIndex = -1;
}

function closeSearchOverlay() {
  $("#search-overlay").style.display = "none";
}

async function performDocumentSearch() {
  if (!state.currentAct) return;
  const input = $("#search-document-input") as HTMLInputElement;
  const query = input.value.trim();
  if (query.length < 2) {
    $("#search-results").innerHTML = "";
    $("#search-results-count").textContent = "";
    return;
  }

  try {
    state.searchResults = await api.searchInAct(state.currentAct.act.id, query);
    state.searchIndex = -1;
    renderSearchResults(query);
  } catch (e) {
    showToast(`Search failed: ${e}`, "error");
  }
}

function renderSearchResults(query: string) {
  const container = $("#search-results");
  const count = $("#search-results-count");
  container.innerHTML = "";

  count.textContent = `${state.searchResults.length} result${state.searchResults.length !== 1 ? "s" : ""}`;

  if (state.searchResults.length === 0) {
    container.innerHTML =
      '<div style="padding: 20px; text-align: center; color: var(--text-muted); font-size: 13px;">No results found</div>';
    return;
  }

  for (const result of state.searchResults) {
    const item = document.createElement("div");
    item.className = "search-result-item";

    const label = document.createElement("div");
    label.className = "search-result-label";
    label.textContent = result.article_label;

    const snippet = document.createElement("div");
    snippet.className = "search-result-snippet";
    snippet.innerHTML = highlightQuery(result.snippet, query);

    item.appendChild(label);
    item.appendChild(snippet);
    item.addEventListener("click", () => {
      closeSearchOverlay();
      scrollToArticle(result.article_id);
    });
    container.appendChild(item);
  }
}

function highlightQuery(text: string, query: string): string {
  const escaped = escapeHtml(text);
  const q = query.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  return escaped.replace(new RegExp(`(${q})`, "gi"), "<mark>$1</mark>");
}

// --- Sidebar collapse ---

function toggleSidebar() {
  state.sidebarCollapsed = !state.sidebarCollapsed;
  const sidebar = $("#sidebar");
  sidebar.classList.toggle("collapsed", state.sidebarCollapsed);
  const collapseBtn = $("#btn-collapse-sidebar");
  collapseBtn.textContent = state.sidebarCollapsed ? "▶" : "◀";
  const expandBtn = $("#sidebar-expand-btn");
  expandBtn.classList.toggle("visible", state.sidebarCollapsed);
  localStorage.setItem("sidebarCollapsed", String(state.sidebarCollapsed));
}

// --- Loading overlay ---

function showLoading(text: string = "Loading...") {
  $("#loading-text").textContent = text;
  $("#loading-overlay").style.display = "flex";
}

function hideLoading() {
  $("#loading-overlay").style.display = "none";
}

// --- Import handlers ---

async function handleImportFile() {
  try {
    const path = await api.selectImportFile();
    if (!path) return;

    showLoading("Importing and analyzing document...");
    const result = await api.importFilePath(path);
    await loadActs();
    await selectAct(result.act_id);
    hideLoading();
    showToast(
      `Imported "${result.title}" — ${result.articles_count} articles, ${result.references_count} references`,
    );
  } catch (e) {
    hideLoading();
    showToast(`Import failed: ${e}`, "error");
  }
}

async function handleLoadDemo() {
  try {
    showLoading("Loading demo document...");
    const result = await api.loadDemo();
    await loadActs();
    await loadBookmarks();
    await selectAct(result.act_id);
    hideLoading();
    showToast(
      `Demo loaded: "${result.title}" — ${result.articles_count} articles, ${result.references_count} references`,
    );
  } catch (e) {
    hideLoading();
    showToast(`Failed to load demo: ${e}`, "error");
  }
}

async function handleImportEli() {
  const modal = $("#eli-modal");
  const input = $("#eli-input") as HTMLInputElement;
  input.value = "";
  $("#eli-results").innerHTML = "";
  modal.style.display = "flex";
}

async function performEliImport() {
  const input = $("#eli-input") as HTMLInputElement;
  const eli = input.value.trim();
  if (!eli) {
    showToast("Enter an ELI identifier", "error");
    return;
  }

  try {
    showLoading(`Fetching act from ELI: ${eli}...`);
    const result = await api.importFromEli(eli);
    await loadActs();
    await selectAct(result.act_id);
    hideLoading();
    $("#eli-modal").style.display = "none";
    showToast(
      `Imported "${result.title}" — ${result.articles_count} articles, ${result.references_count} references`,
    );
  } catch (e) {
    hideLoading();
    const msg = String(e);
    if (msg.includes("404") || msg.includes("not found")) {
      showToast(`Act not found on ELI: "${eli}". Check the identifier format (e.g., DU/2023/123).`, "error");
    } else if (msg.includes("timeout") || msg.includes("connect")) {
      showToast("Could not connect to eli.gov.pl. Check your internet connection.", "error");
    } else {
      showToast(`ELI import failed: ${msg}`, "error");
    }
  }
}

async function performEliSearch() {
  const input = $("#eli-input") as HTMLInputElement;
  const query = input.value.trim();
  if (!query) return;

  const results = $("#eli-results");
  results.innerHTML = '<div style="padding: 8px; color: var(--text-muted); font-size: 13px;">Searching...</div>';

  try {
    const acts = await api.searchActsEli(query);
    results.innerHTML = "";

    if (acts.length === 0) {
      results.innerHTML =
        '<div style="padding: 8px; color: var(--text-muted); font-size: 13px;">No results found</div>';
      return;
    }

    for (const act of acts) {
      const item = document.createElement("div");
      item.className = "eli-result-item";
      item.textContent = `${act.title} (${act.year || "?"})`;
      item.addEventListener("click", () => {
        results.querySelectorAll(".eli-result-item").forEach((el) => {
          el.classList.remove("selected");
        });
        item.classList.add("selected");
        (input as HTMLInputElement).value = (act.eli as string) || "";
      });
      results.appendChild(item);
    }
  } catch (e) {
    results.innerHTML = `<div style="padding: 8px; color: var(--danger); font-size: 13px;">Search failed: ${e}</div>`;
  }
}

async function handleDeleteAct() {
  if (!state.currentAct) return;
  const confirmed = confirm(
    `Delete "${state.currentAct.act.title}"? This cannot be undone.`,
  );
  if (!confirmed) return;

  try {
    await api.deleteAct(state.currentAct.act.id);
    showToast("Act deleted");
    state.currentAct = null;
    $("#empty-state").style.display = "flex";
    $("#viewer-container").style.display = "none";
    await loadActs();
  } catch (e) {
    showToast(`Delete failed: ${e}`, "error");
  }
}

async function handleRescan() {
  if (!state.currentAct) return;
  try {
    const count = await api.rescanReferences(state.currentAct.act.id);
    showToast(`Rescanned: found ${count} references`);
    await selectAct(state.currentAct.act.id);
  } catch (e) {
    showToast(`Rescan failed: ${e}`, "error");
  }
}

function toggleReferenceMode() {
  state.settings.reference_mode =
    state.settings.reference_mode === "popup" ? "split" : "popup";
  applySettings();
  api.saveSettings(state.settings).catch(console.error);
  if (state.currentAct) {
    renderDocument();
    closeReferencePanel();
  }
}

function openSettings() {
  const modal = $("#settings-modal");
  ($("#setting-reference-mode") as HTMLSelectElement).value = state.settings.reference_mode;
  ($("#setting-theme") as HTMLSelectElement).value = state.settings.theme;
  ($("#setting-font-size") as HTMLInputElement).value = String(state.settings.font_size);
  $("#font-size-value").textContent = String(state.settings.font_size);
  modal.style.display = "flex";
}

async function saveSettingsFromModal() {
  state.settings.reference_mode = ($("#setting-reference-mode") as HTMLSelectElement).value;
  state.settings.theme = ($("#setting-theme") as HTMLSelectElement).value;
  state.settings.font_size = parseInt(($("#setting-font-size") as HTMLInputElement).value, 10);

  try {
    await api.saveSettings(state.settings);
    applySettings();
    $("#settings-modal").style.display = "none";
    if (state.currentAct) {
      renderDocument();
      closeReferencePanel();
    }
    showToast("Settings saved");
  } catch (e) {
    showToast(`Failed to save settings: ${e}`, "error");
  }
}

// --- Event listeners ---

function setupEventListeners() {
  $("#btn-import-file").addEventListener("click", handleImportFile);
  $("#btn-import-eli").addEventListener("click", handleImportEli);
  $("#btn-load-demo").addEventListener("click", handleLoadDemo);
  $("#btn-empty-demo").addEventListener("click", handleLoadDemo);
  $("#btn-settings").addEventListener("click", openSettings);
  $("#btn-toggle-mode").addEventListener("click", toggleReferenceMode);
  $("#btn-rescan").addEventListener("click", handleRescan);
  $("#btn-delete-act").addEventListener("click", handleDeleteAct);
  $("#btn-collapse-sidebar").addEventListener("click", toggleSidebar);
  $("#sidebar-expand-btn").addEventListener("click", toggleSidebar);
  $("#btn-nav-back").addEventListener("click", navigateBack);
  $("#btn-nav-forward").addEventListener("click", navigateForward);
  $("#btn-search-document").addEventListener("click", openSearchOverlay);

  $("#search-acts").addEventListener("input", (e) => {
    state.searchQuery = (e.target as HTMLInputElement).value;
    renderActsList();
  });

  document.querySelectorAll(".sidebar-tab").forEach((tab) => {
    tab.addEventListener("click", () => {
      switchTab((tab as HTMLElement).dataset.tab || "acts");
    });
  });

  $("#popup-close").addEventListener("click", closePopup);
  $("#popup-overlay").querySelector(".popup-backdrop")!.addEventListener("click", closePopup);

  $("#settings-close").addEventListener("click", () => {
    $("#settings-modal").style.display = "none";
  });
  $("#settings-save").addEventListener("click", saveSettingsFromModal);
  $("#settings-modal").querySelector(".modal-backdrop")!.addEventListener("click", () => {
    $("#settings-modal").style.display = "none";
  });

  $("#setting-font-size").addEventListener("input", (e) => {
    $("#font-size-value").textContent = (e.target as HTMLInputElement).value;
  });

  $("#eli-close").addEventListener("click", () => {
    $("#eli-modal").style.display = "none";
  });
  $("#eli-search").addEventListener("click", performEliSearch);
  $("#eli-import").addEventListener("click", performEliImport);
  $("#eli-modal").querySelector(".modal-backdrop")!.addEventListener("click", () => {
    $("#eli-modal").style.display = "none";
  });

  // Search overlay
  $("#search-close").addEventListener("click", closeSearchOverlay);
  $("#search-document-input").addEventListener("input", performDocumentSearch);
  $("#search-overlay").addEventListener("click", (e) => {
    if (e.target === $("#search-overlay")) closeSearchOverlay();
  });

  // Reference link clicks and hover
  document.addEventListener("click", (e) => {
    const target = e.target as HTMLElement;
    if (target.classList.contains("ref-link")) {
      e.preventDefault();
      hideRefTooltip();
      handleReferenceClick(target);
    }
  });

  document.addEventListener("mouseover", (e) => {
    const target = e.target as HTMLElement;
    if (target.classList.contains("ref-link")) {
      tooltipTimeout = setTimeout(() => {
        const rect = target.getBoundingClientRect();
        showRefTooltip(target, rect.left, rect.bottom);
      }, 400);
    }
  });

  document.addEventListener("mouseout", (e) => {
    const target = e.target as HTMLElement;
    if (target.classList.contains("ref-link")) {
      hideRefTooltip();
    }
  });

  // Keyboard shortcuts
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      closePopup();
      closeReferencePanel();
      closeSearchOverlay();
      hideRefTooltip();
      $("#settings-modal").style.display = "none";
      $("#eli-modal").style.display = "none";
      return;
    }

    if ((e.ctrlKey || e.metaKey) && e.key === "f") {
      e.preventDefault();
      openSearchOverlay();
      return;
    }

    if ((e.ctrlKey || e.metaKey) && e.key === "k") {
      e.preventDefault();
      ($( "#search-acts") as HTMLInputElement).focus();
      return;
    }

    if ((e.ctrlKey || e.metaKey) && e.key === "b") {
      e.preventDefault();
      toggleSidebar();
      return;
    }

    if (e.altKey && e.key === "ArrowLeft") {
      e.preventDefault();
      navigateBack();
      return;
    }

    if (e.altKey && e.key === "ArrowRight") {
      e.preventDefault();
      navigateForward();
      return;
    }
  });

  // System theme change listener
  window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => {
    if (state.settings.theme === "system") applySettings();
  });
}

// --- Init ---

async function init() {
  setupEventListeners();

  const savedCollapsed = localStorage.getItem("sidebarCollapsed");
  if (savedCollapsed === "true") {
    state.sidebarCollapsed = true;
    $("#sidebar").classList.add("collapsed");
    $("#btn-collapse-sidebar").textContent = "▶";
    $("#sidebar-expand-btn").classList.add("visible");
  }

  await loadSettings();
  await loadActs();
  await loadBookmarks();
  await loadReadingHistory();

  // Restore last viewed act
  try {
    const lastActId = await api.getLastViewedAct();
    if (lastActId) {
      const exists = state.acts.some((a) => a.id === lastActId);
      if (exists) {
        await selectAct(lastActId);
        return;
      }
    }
  } catch {
    // ignore
  }
}

init();
