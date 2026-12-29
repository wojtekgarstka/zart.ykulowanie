import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  ActWithArticles,
  AppSettings,
  Article,
  Bookmark,
  BookmarkWithArticle,
  CrossReference,
  ImportResult,
  LegalAct,
  ReadingHistoryEntry,
  ReferenceTarget,
  SearchResult,
} from "./types";

export async function listActs(): Promise<LegalAct[]> {
  return invoke<LegalAct[]>("list_acts");
}

export async function getAct(id: string): Promise<ActWithArticles> {
  return invoke<ActWithArticles>("get_act", { id });
}

export async function getArticle(
  articleId: string,
): Promise<[Article, CrossReference[]]> {
  return invoke<[Article, CrossReference[]]>("get_article", { articleId });
}

export async function resolveReference(
  targetActId: string | null,
  targetArticleNumber: string | null,
  sourceActId: string,
): Promise<ReferenceTarget | null> {
  return invoke<ReferenceTarget | null>("resolve_reference", {
    targetActId,
    targetArticleNumber,
    sourceActId,
  });
}

export async function selectImportFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    filters: [
      {
        name: "Legal Documents",
        extensions: ["html", "htm", "pdf", "txt"],
      },
    ],
  });

  if (!selected || typeof selected !== "string") {
    return null;
  }
  return selected;
}

export async function importFilePath(path: string): Promise<ImportResult> {
  return invoke<ImportResult>("import_file", { path });
}

export async function importFromEli(eli: string): Promise<ImportResult> {
  return invoke<ImportResult>("import_from_eli", { eli });
}

export async function deleteAct(id: string): Promise<void> {
  return invoke<void>("delete_act", { id });
}

export async function getSettings(): Promise<AppSettings> {
  return invoke<AppSettings>("get_settings");
}

export async function saveSettings(settings: AppSettings): Promise<void> {
  return invoke<void>("save_settings", { settings });
}

export async function searchActsEli(
  query: string,
): Promise<Array<Record<string, unknown>>> {
  return invoke<Array<Record<string, unknown>>>("search_acts_eli", { query });
}

export async function rescanReferences(actId: string): Promise<number> {
  return invoke<number>("rescan_references", { actId });
}

export async function addBookmark(
  articleId: string,
  actId: string,
  note?: string,
): Promise<Bookmark> {
  return invoke<Bookmark>("add_bookmark", { articleId, actId, note });
}

export async function removeBookmark(articleId: string): Promise<void> {
  return invoke<void>("remove_bookmark", { articleId });
}

export async function isBookmarked(articleId: string): Promise<boolean> {
  return invoke<boolean>("is_bookmarked", { articleId });
}

export async function listBookmarks(): Promise<BookmarkWithArticle[]> {
  return invoke<BookmarkWithArticle[]>("list_bookmarks");
}

export async function addReadingHistory(
  actId: string,
  articleId?: string,
): Promise<void> {
  return invoke<void>("add_reading_history", { actId, articleId });
}

export async function getReadingHistory(
  limit?: number,
): Promise<ReadingHistoryEntry[]> {
  return invoke<ReadingHistoryEntry[]>("get_reading_history", { limit });
}

export async function searchInAct(
  actId: string,
  query: string,
): Promise<SearchResult[]> {
  return invoke<SearchResult[]>("search_in_act", { actId, query });
}

export async function searchAllActs(query: string): Promise<SearchResult[]> {
  return invoke<SearchResult[]>("search_all_acts", { query });
}

export async function getLastViewedAct(): Promise<string | null> {
  return invoke<string | null>("get_last_viewed_act");
}

export async function getArticleReferenceCount(
  articleId: string,
): Promise<number> {
  return invoke<number>("get_article_reference_count", { articleId });
}

export async function loadDemo(): Promise<ImportResult> {
  return invoke<ImportResult>("load_demo");
}

export async function renameAct(id: string, newTitle: string): Promise<void> {
  return invoke<void>("rename_act", { id, newTitle });
}
