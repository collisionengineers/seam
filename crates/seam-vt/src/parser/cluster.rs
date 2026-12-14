//! One grapheme cluster at a time, by UAX #29 (extended grapheme clusters).

use unicode_segmentation::UnicodeSegmentation;

use super::MAX_CLUSTER_BYTES;

/// The cluster being collected.
#[derive(Debug)]
pub(super) struct Cluster {
    bytes: [u8; MAX_CLUSTER_BYTES],
    len: u8,
}

impl Default for Cluster {
    fn default() -> Self {
        Self {
            bytes: [0; MAX_CLUSTER_BYTES],
            len: 0,
        }
    }
}

impl Cluster {
    pub(super) fn text(&self) -> &str {
        let bytes = &self.bytes[..usize::from(self.len)];
        core::str::from_utf8(bytes).unwrap_or_default()
    }

    /// Whether `c` continues the cluster being held; when it does, it is added.
    /// What is held is never a prefix of a longer cluster, so the question is
    /// whether `held + c` is still one cluster. An ASCII scalar never continues
    /// an ASCII cluster, which needs no tables.
    pub(super) fn extend(&mut self, c: char) -> bool {
        let len = usize::from(self.len);
        let held = self.text();
        if len != 0 && (len + c.len_utf8() > MAX_CLUSTER_BYTES || !continues(held, c)) {
            return false;
        }
        let mut buffer = [0; 4];
        let encoded = c.encode_utf8(&mut buffer);
        self.bytes[len..len + encoded.len()].copy_from_slice(encoded.as_bytes());
        self.len += u8::try_from(encoded.len()).unwrap_or(u8::MAX);
        true
    }

    pub(super) fn clear(&mut self) {
        self.len = 0;
    }
}

fn continues(held: &str, c: char) -> bool {
    if held.is_ascii() && c.is_ascii() {
        return false;
    }
    let mut text = [0; MAX_CLUSTER_BYTES + 4];
    let len = held.len();
    text[..len].copy_from_slice(held.as_bytes());
    let mut buffer = [0; 4];
    let encoded = c.encode_utf8(&mut buffer);
    text[len..len + encoded.len()].copy_from_slice(encoded.as_bytes());
    let whole = core::str::from_utf8(&text[..len + encoded.len()]).unwrap_or("");
    let mut clusters = whole.graphemes(true);
    clusters
        .next()
        .is_some_and(|first| first.len() == whole.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clusters(text: &str) -> Vec<String> {
        let mut cluster = Cluster::default();
        let mut out = Vec::new();
        for c in text.chars() {
            if !cluster.extend(c) {
                out.push(cluster.text().to_owned());
                cluster.clear();
                assert!(cluster.extend(c));
            }
        }
        if !cluster.text().is_empty() {
            out.push(cluster.text().to_owned());
        }
        out
    }

    #[test]
    fn agrees_with_uax_29() {
        assert_eq!(clusters("abc"), ["a", "b", "c"]);
        assert_eq!(clusters("e\u{301}x"), ["e\u{301}", "x"]);
        assert_eq!(clusters("\u{301}"), ["\u{301}"]);
        assert_eq!(clusters("👩\u{200D}💻!"), ["👩\u{200D}💻", "!"]);
        assert_eq!(clusters("🇺🇸🇫🇷"), ["🇺🇸", "🇫🇷"]);
        assert_eq!(
            clusters("\u{1100}\u{1161}\u{11A8}k"),
            ["\u{1100}\u{1161}\u{11A8}", "k"]
        );
        assert_eq!(clusters("\u{600}1"), ["\u{600}1"]);
        for text in [
            "e\u{301}x",
            "👩\u{200D}💻!",
            "\u{600}1",
            "a\u{600}b",
            "\u{1F1E6}\u{1F1E7}\u{1F1E8}",
        ] {
            let expected: Vec<String> = text.graphemes(true).map(str::to_owned).collect();
            assert_eq!(clusters(text), expected, "{text}");
        }
    }

    #[test]
    fn a_cluster_is_cut_at_the_cap() {
        let long: String = "e".to_owned() + &"\u{301}".repeat(40);
        let parts = clusters(&long);
        assert_eq!(parts.len(), 2);
        assert!(parts[0].len() <= MAX_CLUSTER_BYTES);
        assert!(parts[0].ends_with('\u{301}'));
        assert_eq!(parts[0].len() + parts[1].len(), long.len());
    }
}
