use crate::db::generate_id;
use crate::models::CrossReference;
use regex::Regex;
use std::collections::HashMap;

pub struct ReferenceDetector {
    patterns: Vec<RefPattern>,
}

struct RefPattern {
    regex: Regex,
    ref_type: &'static str,
    extract: fn(&regex::Captures) -> RefMatch,
}

#[derive(Debug, Clone)]
pub struct RefMatch {
    pub target_act_id: Option<String>,
    pub target_article_number: Option<String>,
    pub target_paragraph: Option<String>,
    pub raw_text: String,
}

impl ReferenceDetector {
    pub fn new() -> Self {
        let patterns = vec![
            // Most specific patterns first — they win dedup conflicts
            RefPattern {
                regex: Regex::new(r"\b[Zz]ob\.?\s+([Aa]rt\.?\s*\d+[a-zA-Z]?(?:\s+ust\.?\s*\d+)?)").unwrap(),
                ref_type: "see",
                extract: |caps| {
                    let inner = caps.get(1).unwrap().as_str();
                    let art_re = Regex::new(r"(\d+[a-zA-Z]?)").unwrap();
                    let num = art_re.captures(inner).and_then(|c| c.get(1)).map(|m| m.as_str().to_string());
                    RefMatch {
                        target_act_id: None,
                        target_article_number: num,
                        target_paragraph: None,
                        raw_text: caps.get(0).unwrap().as_str().to_string(),
                    }
                },
            },
            RefPattern {
                regex: Regex::new(r"\b[Uu]staw\w*\s+z\s+dnia\s+([\d\s\w]+?)\s+(\d{4})\s*r\.?(?:\s+Nr\s+\d+)?(?:\s+poz\.?\s+(\d+))?").unwrap(),
                ref_type: "external_act",
                extract: |caps| RefMatch {
                    target_act_id: None,
                    target_article_number: None,
                    target_paragraph: None,
                    raw_text: caps.get(0).unwrap().as_str().to_string(),
                },
            },
            RefPattern {
                regex: Regex::new(r"\b[Kk]odeksu\s+(\w+)").unwrap(),
                ref_type: "code",
                extract: |caps| RefMatch {
                    target_act_id: None,
                    target_article_number: None,
                    target_paragraph: Some(format!("Kodeks {}", caps.get(1).unwrap().as_str())),
                    raw_text: caps.get(0).unwrap().as_str().to_string(),
                },
            },
            // Article with optional ust/pkt/lit — word boundary prevents matching inside words
            RefPattern {
                regex: Regex::new(r"\b[Aa]rt\.?\s*(\d+[a-zA-Z]?)(?:\s+ust\.?\s*(\d+))?(?:\s+pkt\.?\s*(\d+))?(?:\s+lit\.?\s*([a-zA-Z]))?").unwrap(),
                ref_type: "article",
                extract: |caps| RefMatch {
                    target_act_id: None,
                    target_article_number: caps.get(1).map(|m| m.as_str().to_string()),
                    target_paragraph: caps.get(2).map(|m| format!("ust. {}", m.as_str())),
                    raw_text: caps.get(0).unwrap().as_str().to_string(),
                },
            },
            RefPattern {
                regex: Regex::new(r"§\s*(\d+[a-zA-Z]?)(?:\s+ust\.?\s*(\d+))?").unwrap(),
                ref_type: "paragraph",
                extract: |caps| RefMatch {
                    target_act_id: None,
                    target_article_number: caps.get(1).map(|m| m.as_str().to_string()),
                    target_paragraph: caps.get(2).map(|m| format!("ust. {}", m.as_str())),
                    raw_text: caps.get(0).unwrap().as_str().to_string(),
                },
            },
            // Bare "ust. N" — word boundary + requires digits so "ustawa" etc. won't match
            RefPattern {
                regex: Regex::new(r"\b[Uu]st\.?\s+(\d+)(?:\s+pkt\.?\s*(\d+))?").unwrap(),
                ref_type: "ust",
                extract: |caps| RefMatch {
                    target_act_id: None,
                    target_article_number: None,
                    target_paragraph: Some(format!("ust. {}", caps.get(1).unwrap().as_str())),
                    raw_text: caps.get(0).unwrap().as_str().to_string(),
                },
            },
            RefPattern {
                regex: Regex::new(r"\b[Pp]kt\.?\s+(\d+)").unwrap(),
                ref_type: "pkt",
                extract: |caps| RefMatch {
                    target_act_id: None,
                    target_article_number: None,
                    target_paragraph: Some(format!("pkt {}", caps.get(1).unwrap().as_str())),
                    raw_text: caps.get(0).unwrap().as_str().to_string(),
                },
            },
        ];

        Self { patterns }
    }

    /// Convert a byte offset to a character (Unicode scalar value) offset.
    /// Rust regex returns byte offsets; JS string.slice() uses UTF-16 code units.
    /// For BMP characters (including all Polish diacritics), char count == UTF-16 units.
    fn byte_to_char_offset(text: &str, byte_offset: usize) -> usize {
        text[..byte_offset].chars().count()
    }

    pub fn detect(&self, text: &str, source_article_id: &str) -> Vec<CrossReference> {
        let mut references = Vec::new();
        let mut seen_spans: Vec<(usize, usize)> = Vec::new();

        for pattern in &self.patterns {
            for caps in pattern.regex.captures_iter(text) {
                let mat = caps.get(0).unwrap();
                let start_byte = mat.start();
                let end_byte = mat.end();

                // Convert byte offsets to character offsets for JS compatibility
                let start = Self::byte_to_char_offset(text, start_byte);
                let end = Self::byte_to_char_offset(text, end_byte);

                // Skip if this span overlaps significantly with an already-accepted span.
                // Patterns are ordered most-specific-first, so earlier matches win.
                let overlaps = seen_spans.iter().any(|(s, e)| {
                    // Contained within existing span
                    (start >= *s && end <= *e) ||
                    // Contains existing span (less specific pattern matching broader text)
                    (start <= *s && end >= *e) ||
                    // Partial overlap
                    (start < *e && end > *s)
                });
                if overlaps {
                    continue;
                }

                let ref_match = (pattern.extract)(&caps);
                references.push(CrossReference {
                    id: generate_id(),
                    source_article_id: source_article_id.to_string(),
                    target_act_id: ref_match.target_act_id,
                    target_article_number: ref_match.target_article_number,
                    target_paragraph: ref_match.target_paragraph,
                    raw_text: ref_match.raw_text,
                    start_offset: start,
                    end_offset: end,
                    ref_type: pattern.ref_type.to_string(),
                });

                seen_spans.push((start, end));
            }
        }

        references.sort_by_key(|r| r.start_offset);
        references
    }

    pub fn detect_all(
        &self,
        articles: &[(String, String)],
    ) -> HashMap<String, Vec<CrossReference>> {
        let mut result = HashMap::new();
        for (article_id, content) in articles {
            let refs = self.detect(content, article_id);
            if !refs.is_empty() {
                result.insert(article_id.clone(), refs);
            }
        }
        result
    }
}

impl Default for ReferenceDetector {
    fn default() -> Self {
        Self::new()
    }
}
