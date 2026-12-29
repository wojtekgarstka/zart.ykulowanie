import "./style.css";
import * as api from "./api";
import type {
  ActWithArticles,
  AppSettings,
  Article,
  CrossReference,
  LegalAct,
  ReferenceTarget,
} from "./types";

interface AppState {
  acts: LegalAct[];
  currentAct: ActWithArticles | null;
  settings: AppSettings;
  searchQuery: string;
  articleRefs: Map<string, CrossReference[]>;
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
  document.documentElement.setAttribute("data-theme", state.settings.theme);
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

    item.appendChild(title);
    item.appendChild(meta);
    item.addEventListener("click", () => selectAct(act.id));
    container.appendChild(item);
  }
}

async function selectAct(actId: string) {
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

    $("#empty-state").style.display = "none";
    $("#viewer-container").style.display = "flex";
    $("#act-title").textContent = actData.act.title;

    renderDocument();
    renderActsList();
    closeReferencePanel();
  } catch (e) {
    showToast(`Failed to load act: ${e}`, "error");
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
    const articleEl = renderArticle(article, state.articleRefs.get(article.id) || []);
    panel.appendChild(articleEl);
  }
}

function renderArticle(article: Article, refs: CrossReference[]): HTMLElement {
  const articleEl = document.createElement("div");
  articleEl.className = "article";
  articleEl.id = `article-${article.id}`;

  const label = document.createElement("div");
  label.className = "article-label";
  label.textContent = article.label;
  articleEl.appendChild(label);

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

async function handleImportFile() {
  try {
    const result = await api.importFile();
    if (result) {
      showToast(
        `Imported "${result.title}" — ${result.articles_count} articles, ${result.references_count} references`,
      );
      await loadActs();
      await selectAct(result.act_id);
    }
  } catch (e) {
    showToast(`Import failed: ${e}`, "error");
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
    const result = await api.importFromEli(eli);
    showToast(
      `Imported "${result.title}" — ${result.articles_count} articles, ${result.references_count} references`,
    );
    $("#eli-modal").style.display = "none";
    await loadActs();
    await selectAct(result.act_id);
  } catch (e) {
    showToast(`ELI import failed: ${e}`, "error");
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
  ( $("#setting-reference-mode") as HTMLSelectElement ).value = state.settings.reference_mode;
  ( $("#setting-theme") as HTMLSelectElement ).value = state.settings.theme;
  ( $("#setting-font-size") as HTMLInputElement ).value = String(state.settings.font_size);
  $("#font-size-value").textContent = String(state.settings.font_size);
  modal.style.display = "flex";
}

async function saveSettingsFromModal() {
  state.settings.reference_mode = ( $("#setting-reference-mode") as HTMLSelectElement ).value;
  state.settings.theme = ( $("#setting-theme") as HTMLSelectElement ).value;
  state.settings.font_size = parseInt(( $("#setting-font-size") as HTMLInputElement ).value, 10);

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

function setupEventListeners() {
  $("#btn-import-file").addEventListener("click", handleImportFile);
  $("#btn-import-eli").addEventListener("click", handleImportEli);
  $("#btn-settings").addEventListener("click", openSettings);
  $("#btn-toggle-mode").addEventListener("click", toggleReferenceMode);
  $("#btn-rescan").addEventListener("click", handleRescan);
  $("#btn-delete-act").addEventListener("click", handleDeleteAct);

  $("#search-acts").addEventListener("input", (e) => {
    state.searchQuery = (e.target as HTMLInputElement).value;
    renderActsList();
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

  document.addEventListener("click", (e) => {
    const target = e.target as HTMLElement;
    if (target.classList.contains("ref-link")) {
      e.preventDefault();
      handleReferenceClick(target);
    }
  });

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      closePopup();
      closeReferencePanel();
      $("#settings-modal").style.display = "none";
      $("#eli-modal").style.display = "none";
    }
  });
}

async function init() {
  setupEventListeners();
  await loadSettings();
  await loadActs();
}

init();
