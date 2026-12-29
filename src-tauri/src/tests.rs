#[cfg(test)]
mod tests {
    use crate::parser;
    use crate::references::ReferenceDetector;

    // === Offset encoding tests (byte vs char) ===

    #[test]
    fn test_offsets_with_polish_chars_before_reference() {
        // Polish diacritics are 2 bytes in UTF-8 but 1 char. Offsets must be char-based.
        let detector = ReferenceDetector::new();
        let text = "Zażółć gęślą jaźń art. 42 koniec";
        let refs = detector.detect(text, "src-1");
        assert_eq!(refs.len(), 1);
        let r = &refs[0];
        // Verify the char offsets slice correctly
        let chars: Vec<char> = text.chars().collect();
        let sliced: String = chars[r.start_offset..r.end_offset].iter().collect();
        assert_eq!(sliced, "art. 42", "Char offsets must slice exactly 'art. 42'");
    }

    #[test]
    fn test_offsets_with_many_polish_chars() {
        let detector = ReferenceDetector::new();
        let text = "ĄĆĘŁŃÓŚŹŻ ąćęłńóśźż „cudzysłów” — art. 7 i art. 8.";
        let refs = detector.detect(text, "src-1");
        assert!(refs.len() >= 2, "Should find both art. 7 and art. 8");
        let chars: Vec<char> = text.chars().collect();
        for r in &refs {
            let sliced: String = chars[r.start_offset..r.end_offset].iter().collect();
            assert!(sliced.contains("art."), "Slice '{}' should contain 'art.'", sliced);
        }
    }

    #[test]
    fn test_no_partial_word_match() {
        // "określają" should NOT produce a highlight on "kreśla" or any fragment
        let detector = ReferenceDetector::new();
        let text = "przepisy określają zasady";
        let refs = detector.detect(text, "src-1");
        assert_eq!(refs.len(), 0, "No references in plain text without citations");
    }

    #[test]
    fn test_multiple_articles_connected_by_i() {
        let detector = ReferenceDetector::new();
        let text = "przepisy art. 7 i art. 8 określają";
        let refs = detector.detect(text, "src-1");
        let art_refs: Vec<_> = refs.iter().filter(|r| r.ref_type == "article").collect();
        assert_eq!(art_refs.len(), 2, "Should detect both art. 7 and art. 8");
        assert_eq!(art_refs[0].target_article_number.as_deref(), Some("7"));
        assert_eq!(art_refs[1].target_article_number.as_deref(), Some("8"));
    }

    #[test]
    fn test_label_not_in_content_causes_no_self_reference() {
        // Simulates the parser fix: content should NOT include "Art. N." label
        let detector = ReferenceDetector::new();
        // This is what content looks like AFTER the parser fix (label excluded)
        let content = "Ustawa określa zasady wykonywania mandatu.";
        let refs = detector.detect(content, "src-1");
        assert_eq!(refs.len(), 0, "Clean content should have no self-references");
    }

    // === Reference detection tests ===

    #[test]
    fn test_detect_simple_article_reference() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect("Zgodnie z art. 123 niniejszej ustawy", "src-1");
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].target_article_number.as_deref(), Some("123"));
        assert_eq!(refs[0].ref_type, "article");
    }

    #[test]
    fn test_detect_article_with_ust() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect("przepisy art. 5 ust. 2 stosuje się", "src-1");
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].target_article_number.as_deref(), Some("5"));
        assert_eq!(refs[0].target_paragraph.as_deref(), Some("ust. 2"));
    }

    #[test]
    fn test_detect_article_with_ust_and_pkt() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect("na podstawie art. 10 ust. 3 pkt 2", "src-1");
        assert!(!refs.is_empty());
        let art_ref = refs.iter().find(|r| r.ref_type == "article").unwrap();
        assert_eq!(art_ref.target_article_number.as_deref(), Some("10"));
        assert_eq!(art_ref.target_paragraph.as_deref(), Some("ust. 3"));
    }

    #[test]
    fn test_detect_paragraph_section_sign() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect("zgodnie z § 15 rozporządzenia", "src-1");
        assert!(!refs.is_empty());
        let para_ref = refs.iter().find(|r| r.ref_type == "paragraph").unwrap();
        assert_eq!(para_ref.target_article_number.as_deref(), Some("15"));
    }

    #[test]
    fn test_detect_ust_alone() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect("przepis ust. 4 stosuje się odpowiednio", "src-1");
        assert!(!refs.is_empty());
        let ust_ref = refs.iter().find(|r| r.ref_type == "ust").unwrap();
        assert_eq!(ust_ref.target_paragraph.as_deref(), Some("ust. 4"));
    }

    #[test]
    fn test_detect_pkt_alone() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect("w przypadkach określonych w pkt 3", "src-1");
        assert!(!refs.is_empty());
        let pkt_ref = refs.iter().find(|r| r.ref_type == "pkt").unwrap();
        assert_eq!(pkt_ref.target_paragraph.as_deref(), Some("pkt 3"));
    }

    #[test]
    fn test_detect_zob_reference() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect("zob. art. 7 niniejszej ustawy", "src-1");
        assert!(!refs.is_empty());
        let see_ref = refs.iter().find(|r| r.ref_type == "see").unwrap();
        assert_eq!(see_ref.target_article_number.as_deref(), Some("7"));
    }

    #[test]
    fn test_detect_external_act_reference() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect(
            "na zasadach określonych w ustawie z dnia 15 stycznia 2020 r.",
            "src-1",
        );
        assert!(!refs.is_empty());
        assert!(refs.iter().any(|r| r.ref_type == "external_act"));
    }

    #[test]
    fn test_detect_code_reference() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect("przepisy Kodeksu cywilnego stosuje się", "src-1");
        assert!(!refs.is_empty());
        assert!(refs.iter().any(|r| r.ref_type == "code"));
    }

    #[test]
    fn test_no_duplicate_overlapping_refs() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect("zob. art. 7", "src-1");
        // Should detect "zob. art. 7" as a "see" ref, not also "art. 7" as article
        let see_refs: Vec<_> = refs.iter().filter(|r| r.ref_type == "see").collect();
        let art_refs: Vec<_> = refs
            .iter()
            .filter(|r| r.ref_type == "article" && r.target_article_number.as_deref() == Some("7"))
            .collect();
        assert_eq!(see_refs.len(), 1);
        assert_eq!(art_refs.len(), 0, "Should not duplicate art. 7 inside zob. art. 7");
    }

    #[test]
    fn test_multiple_references_in_text() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect(
            "Zgodnie z art. 5 ust. 2 oraz art. 10 pkt 3, zob. też § 15",
            "src-1",
        );
        assert!(refs.len() >= 3, "Expected at least 3 references, got {}", refs.len());
    }

    #[test]
    fn test_no_references_in_plain_text() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect("To jest zwykły tekst bez żadnych odnośników.", "src-1");
        assert_eq!(refs.len(), 0);
    }

    #[test]
    fn test_reference_offsets_are_correct() {
        let detector = ReferenceDetector::new();
        let text = " abc art. 42 def ";
        let refs = detector.detect(text, "src-1");
        assert_eq!(refs.len(), 1);
        let r = &refs[0];
        assert_eq!(&text[r.start_offset..r.end_offset], "art. 42");
    }

    #[test]
    fn test_article_with_letter_suffix() {
        let detector = ReferenceDetector::new();
        let refs = detector.detect("przepis art. 15a ust. 1", "src-1");
        assert!(!refs.is_empty());
        let art_ref = refs.iter().find(|r| r.ref_type == "article").unwrap();
        assert_eq!(art_ref.target_article_number.as_deref(), Some("15a"));
    }

    // === Parser tests ===

    #[test]
    fn test_parse_html_extracts_title() {
        let html = r#"<html><body><h1>Ustawa z dnia 1 stycznia 2023 r. o testach</h1></body></html>"#;
        let parsed = parser::parse_html_content(html).unwrap();
        assert!(parsed.title.contains("Ustawa"));
        assert!(parsed.title.contains("2023"));
    }

    #[test]
    fn test_parse_html_extracts_act_type() {
        let html = r#"<html><body><h1>Ustawa z dnia 1 stycznia 2023 r.</h1></body></html>"#;
        let parsed = parser::parse_html_content(html).unwrap();
        assert_eq!(parsed.act_type.as_deref(), Some("ustawa"));
    }

    #[test]
    fn test_parse_html_extracts_rozporzadzenie_type() {
        let html = r#"<html><body><h1>Rozporządzenie Ministra z dnia 5 maja 2022 r.</h1></body></html>"#;
        let parsed = parser::parse_html_content(html).unwrap();
        assert_eq!(parsed.act_type.as_deref(), Some("rozporządzenie"));
    }

    #[test]
    fn test_parse_html_extracts_year_and_position() {
        let html = r#"<html><body><h1>Ustawa z dnia 1 stycznia 2023 r. (Dz.U. 2023 poz. 123)</h1></body></html>"#;
        let parsed = parser::parse_html_content(html).unwrap();
        assert_eq!(parsed.year, Some(2023));
        assert_eq!(parsed.position, Some(123));
    }

    #[test]
    fn test_parse_html_extracts_articles_by_class() {
        let html = r#"
        <html><body>
          <h1>Ustawa testowa z 2023 r.</h1>
          <div class="article" data-number="1"><p>Art. 1. Pierwszy artykuł.</p></div>
          <div class="article" data-number="2"><p>Art. 2. Drugi artykuł.</p></div>
          <div class="article" data-number="3"><p>Art. 3. Trzeci artykuł.</p></div>
        </body></html>"#;
        let parsed = parser::parse_html_content(html).unwrap();
        assert_eq!(parsed.articles.len(), 3);
        assert_eq!(parsed.articles[0].number, "1");
        assert_eq!(parsed.articles[1].number, "2");
        assert_eq!(parsed.articles[2].number, "3");
    }

    #[test]
    fn test_parse_html_article_content_preserved() {
        let html = r#"
        <html><body>
          <h1>Ustawa testowa z 2023 r.</h1>
          <div class="article" data-number="1"><p>Art. 1. Treść z odnośnikiem do art. 2.</p></div>
        </body></html>"#;
        let parsed = parser::parse_html_content(html).unwrap();
        assert_eq!(parsed.articles.len(), 1);
        assert!(parsed.articles[0].content.contains("art. 2"));
    }

    #[test]
    fn test_parse_text_content_extracts_articles() {
        let text = "Ustawa z dnia 1 stycznia 2023 r.\n\nArt. 1.\nPierwszy artykuł.\n\nArt. 2.\nDrugi artykuł.\n\nArt. 3.\nTrzeci artykuł.";
        let parsed = parser::parse_text_content(text).unwrap();
        assert!(parsed.articles.len() >= 3);
    }

    #[test]
    fn test_parse_demo_document() {
        let demo = include_str!("../../demo/regulamin_sejmu_demo.html");
        let parsed = parser::parse_html_content(demo).unwrap();
        assert!(parsed.title.contains("mandat") || parsed.title.contains("posła"));
        assert!(parsed.articles.len() >= 10, "Demo should have at least 10 articles, got {}", parsed.articles.len());
        assert_eq!(parsed.act_type.as_deref(), Some("ustawa"));
        assert_eq!(parsed.year, Some(1996));
    }

    #[test]
    fn test_demo_document_has_cross_references() {
        let demo = include_str!("../../demo/regulamin_sejmu_demo.html");
        let parsed = parser::parse_html_content(demo).unwrap();
        let detector = ReferenceDetector::new();

        let mut total_refs = 0;
        for article in &parsed.articles {
            let refs = detector.detect(&article.content, "test");
            total_refs += refs.len();
        }

        assert!(total_refs >= 15, "Demo should have at least 15 cross-references, got {}", total_refs);
    }

    // === Integration: parse + detect ===

    #[test]
    fn test_parse_html_excludes_label_from_content() {
        let html = r#"
        <html><body>
          <h1>Ustawa testowa z 2023 r.</h1>
          <div class="article" data-number="1">
            <div class="article-label">Art. 1.</div>
            <div class="article-content">Treść bez etykiety.</div>
          </div>
        </body></html>"#;
        let parsed = parser::parse_html_content(html).unwrap();
        assert_eq!(parsed.articles.len(), 1);
        let content = &parsed.articles[0].content;
        assert!(!content.contains("Art. 1"), "Content should NOT include the label 'Art. 1'");
        assert!(content.contains("Treść"), "Content should include the actual text");
    }

    #[test]
    fn test_parse_and_detect_pipeline() {
        let html = r#"
        <html><body>
          <h1>Ustawa z dnia 1 stycznia 2023 r. (Dz.U. 2023 poz. 42)</h1>
          <div class="article" data-number="1"><p>Art. 1. Przepis ogólny.</p></div>
          <div class="article" data-number="2"><p>Art. 2. Zobacz art. 1 ust. 2 oraz § 5.</p></div>
          <div class="article" data-number="3"><p>Art. 3. Na podstawie art. 2 pkt 1.</p></div>
        </body></html>"#;

        let parsed = parser::parse_html_content(html).unwrap();
        assert_eq!(parsed.articles.len(), 3);
        assert_eq!(parsed.year, Some(2023));
        assert_eq!(parsed.position, Some(42));

        let detector = ReferenceDetector::new();
        let refs_art2 = detector.detect(&parsed.articles[1].content, "art-2");
        assert!(!refs_art2.is_empty(), "Article 2 should have references");

        let refs_art3 = detector.detect(&parsed.articles[2].content, "art-3");
        assert!(!refs_art3.is_empty(), "Article 3 should have references");
    }
}
