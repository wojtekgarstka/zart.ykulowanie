import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  ActWithArticles,
  AppSettings,
  Article,
  CrossReference,
  ImportResult,
  LegalAct,
  ReferenceTarget,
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

export async function importFile(): Promise<ImportResult | null> {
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

  return invoke<ImportResult>("import_file", { path: selected });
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
