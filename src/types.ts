export interface LegalAct {
  id: string;
  title: string;
  short_title: string | null;
  eli: string | null;
  year: number | null;
  position: number | null;
  act_type: string | null;
  source_path: string | null;
  content_hash: string | null;
  created_at: string;
  updated_at: string;
}

export interface Article {
  id: string;
  act_id: string;
  number: string;
  label: string;
  content: string;
  sort_order: number;
}

export interface CrossReference {
  id: string;
  source_article_id: string;
  target_act_id: string | null;
  target_article_number: string | null;
  target_paragraph: string | null;
  raw_text: string;
  start_offset: number;
  end_offset: number;
  ref_type: string;
}

export interface ActWithArticles {
  act: LegalAct;
  articles: Article[];
}

export interface ReferenceTarget {
  act: LegalAct;
  article: Article | null;
  paragraph: string | null;
}

export interface ImportResult {
  act_id: string;
  title: string;
  articles_count: number;
  references_count: number;
}

export interface AppSettings {
  reference_mode: string;
  theme: string;
  font_size: number;
}

export type ReferenceMode = "popup" | "split";
