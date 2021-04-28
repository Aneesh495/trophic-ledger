use tl_types::TaxonRank;

/// Detects malformed GloBI/literature tokens such as URLs, DOIs, or bibliography citations
/// that must never be promoted into biological taxa.
pub fn is_citation_or_url_noise(raw: &str) -> bool {
    let t = raw.trim();
    if t.is_empty() || t.len() > 120 {
        return true;
    }
    let lower = t.to_ascii_lowercase();
    if lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.contains("doi.org")
        || lower.contains("dx.doi")
        || lower.contains("et al.")
        || lower.contains("journal")
        || lower.contains("volume ")
        || lower.contains("pages ")
    {
        return true;
    }
    // Reject tokens with excessive commas/semicolons typical of author lists
    let commas = t.bytes().filter(|&b| b == b',').count();
    if commas >= 2 {
        return true;
    }
    // Must begin with an ASCII alphabetic letter
    !t.chars().next().map(|c| c.is_ascii_alphabetic()).unwrap_or(false)
}

/// Normalizes a scientific name by stripping parenthetical authorship, qualifiers
/// (`cf.`, `aff.`, `sp.`), and normalizing whitespace/casing to canonical binomial/uninomial form.
pub fn normalize_scientific_name(raw: &str) -> Option<(String, TaxonRank)> {
    if is_citation_or_url_noise(raw) {
        return None;
    }
    // Strip trailing authority in parentheses or comma-separated year
    let mut cleaned = raw.trim().to_string();
    if let Some(idx) = cleaned.find('(') {
        let prefix = cleaned[..idx].trim();
        if !prefix.is_empty() {
            cleaned = prefix.to_string();
        }
    }
    let tokens: Vec<&str> = cleaned
        .split_whitespace()
        .filter(|tok| {
            let l = tok.to_ascii_lowercase();
            !matches!(
                l.as_str(),
                "cf." | "cf" | "aff." | "aff" | "nr." | "nr" | "sensu" | "s.l." | "s.s."
            )
        })
        .collect();
    if tokens.is_empty() {
        return None;
    }

    // Stop before authorship tokens (capitalized second word or year digits)
    let mut parts: Vec<String> = Vec::new();
    for (idx, tok) in tokens.iter().enumerate() {
        let clean_tok = tok.trim_matches(|c: char| !c.is_ascii_alphabetic() && c != '-');
        if clean_tok.is_empty() {
            break;
        }
        if idx == 0 {
            let mut chars = clean_tok.chars();
            if let Some(first) = chars.next() {
                let mut g = String::new();
                g.push(first.to_ascii_uppercase());
                g.push_str(&chars.as_str().to_ascii_lowercase());
                parts.push(g);
            }
        } else {
            let lower = clean_tok.to_ascii_lowercase();
            if matches!(lower.as_str(), "sp" | "spp" | "indet") {
                break;
            }
            // If second token starts uppercase (author name like "Linnaeus"), stop at genus
            if idx == 1 && tok.chars().next().map(|c| c.is_ascii_uppercase()).unwrap_or(false) {
                break;
            }
            if matches!(lower.as_str(), "subsp" | "var" | "f") {
                continue;
            }
            parts.push(lower);
            if parts.len() == 3 {
                break;
            }
        }
    }

    if parts.is_empty() {
        return None;
    }
    let rank = match parts.len() {
        1 => TaxonRank::Genus,
        2 => TaxonRank::Species,
        _ => TaxonRank::Subspecies,
    };
    Some((parts.join(" "), rank))
}

/// Computes Sørensen-Dice character trigram similarity in `[0.0, 1.0]` for fuzzy candidate search.
pub fn trigram_similarity(a: &str, b: &str) -> f64 {
    let ta = trigrams(&a.to_ascii_lowercase());
    let tb = trigrams(&b.to_ascii_lowercase());
    if ta.is_empty() || tb.is_empty() {
        return 0.0;
    }
    let mut inter = 0usize;
    for g in &ta {
        if tb.contains(g) {
            inter += 1;
        }
    }
    (2.0 * inter as f64) / ((ta.len() + tb.len()) as f64)
}

fn trigrams(s: &str) -> Vec<[u8; 3]> {
    let padded = format!("  {} ", s);
    let bytes = padded.as_bytes();
    if bytes.len() < 3 {
        return Vec::new();
    }
    let mut out: Vec<[u8; 3]> = bytes.windows(3).map(|w| [w[0], w[1], w[2]]).collect();
    out.sort_unstable();
    out.dedup();
    out
}
