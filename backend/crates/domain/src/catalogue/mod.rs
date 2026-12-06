//! Catalogue rules (story 1-4, AD-10): languages, the opaque keyset cursor, and the
//! derived price and rating fields. Pure functions, no I/O.

/// Products per listing page.
pub const PAGE_SIZE: i64 = 20;

/// A language catalogue text is served in (FR-29.AC-5). English is the fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Es,
}

impl Lang {
    /// Parses a `lang` query value; `None` for anything outside the closed set.
    pub fn parse(value: &str) -> Option<Lang> {
        match value {
            "en" => Some(Lang::En),
            "es" => Some(Lang::Es),
            _ => None,
        }
    }

    /// The value stored in `*_translations.lang`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Es => "es",
        }
    }
}

/// Position after the last row of a page: (sort key, id), with id as the final
/// tie-break (ADR 0035). Encoded as base64url of 8 bytes big-endian sort key and the
/// 16 id bytes, so clients treat it as opaque.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cursor {
    pub sort_key: i64,
    pub id: [u8; 16],
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
const RAW_LEN: usize = 24;
const ENCODED_LEN: usize = 32;

impl Cursor {
    pub fn encode(&self) -> String {
        let mut raw = [0u8; RAW_LEN];
        raw[..8].copy_from_slice(&self.sort_key.to_be_bytes());
        raw[8..].copy_from_slice(&self.id);
        let mut out = String::with_capacity(ENCODED_LEN);
        for chunk in raw.chunks(3) {
            let n = (u32::from(chunk[0]) << 16) | (u32::from(chunk[1]) << 8) | u32::from(chunk[2]);
            for shift in [18, 12, 6, 0] {
                out.push(char::from(B64[((n >> shift) & 0x3f) as usize]));
            }
        }
        out
    }

    /// Decodes a cursor made by [`Cursor::encode`]; `None` for anything else.
    pub fn decode(value: &str) -> Option<Cursor> {
        let bytes = value.as_bytes();
        if bytes.len() != ENCODED_LEN {
            return None;
        }
        let mut raw = [0u8; RAW_LEN];
        for (i, quad) in bytes.chunks(4).enumerate() {
            let mut n = 0u32;
            for &c in quad {
                let v = B64.iter().position(|&b| b == c)?;
                n = (n << 6) | v as u32;
            }
            raw[i * 3] = (n >> 16) as u8;
            raw[i * 3 + 1] = (n >> 8) as u8;
            raw[i * 3 + 2] = n as u8;
        }
        let mut key = [0u8; 8];
        key.copy_from_slice(&raw[..8]);
        let mut id = [0u8; 16];
        id.copy_from_slice(&raw[8..]);
        Some(Cursor {
            sort_key: i64::from_be_bytes(key),
            id,
        })
    }
}

/// Whole percent off, rounded half up; `None` when there is no discount or it rounds
/// to 0% (C-7), so the original price is shown only with a visible discount.
pub fn discount_percentage(price_eur_minor: i64, original_eur_minor: Option<i64>) -> Option<i32> {
    let original = original_eur_minor?;
    if original <= 0 || original <= price_eur_minor || price_eur_minor < 0 {
        return None;
    }
    let off = i128::from(original - price_eur_minor) * 100;
    let pct = (off * 2 + i128::from(original)) / (i128::from(original) * 2);
    // A discount that rounds to 0% is shown as no discount.
    i32::try_from(pct).ok().filter(|&p| p > 0)
}

/// The average to show: `None` whenever there are no ratings (C-7).
pub fn rating_average(average: Option<f64>, count: i32) -> Option<f64> {
    if count <= 0 { None } else { average }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ac4_lang_parses_only_en_and_es_and_defaults_to_en() {
        assert_eq!(Lang::parse("en"), Some(Lang::En));
        assert_eq!(Lang::parse("es"), Some(Lang::Es));
        for bad in ["", "EN", "fr", "es-ES"] {
            assert_eq!(Lang::parse(bad), None, "{bad}");
        }
        assert_eq!(Lang::default().code(), "en");
    }

    #[test]
    fn ac3_cursor_round_trips_extremes() {
        for (key, id) in [
            (0, [0u8; 16]),
            (i64::MIN, [0xff; 16]),
            (i64::MAX, [7; 16]),
            (-1, [0x80; 16]),
        ] {
            let cursor = Cursor { sort_key: key, id };
            let text = cursor.encode();
            assert_eq!(text.len(), 32);
            assert!(
                text.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
            );
            assert_eq!(Cursor::decode(&text), Some(cursor));
        }
    }

    #[test]
    fn ac3_cursor_rejects_malformed_text() {
        let good = Cursor {
            sort_key: 5,
            id: [1; 16],
        }
        .encode();
        for bad in [
            "",
            "abc",
            &good[..31],
            &format!("{good}A"),
            &good.replace(|_| true, "="),
            "0",
        ] {
            assert_eq!(Cursor::decode(bad), None, "{bad}");
        }
    }

    #[test]
    fn ac4_discount_is_null_without_a_higher_original() {
        assert_eq!(discount_percentage(1000, None), None);
        assert_eq!(discount_percentage(1000, Some(1000)), None);
        assert_eq!(discount_percentage(1000, Some(900)), None);
        assert_eq!(discount_percentage(750, Some(1000)), Some(25));
        assert_eq!(discount_percentage(667, Some(1000)), Some(33));
        assert_eq!(discount_percentage(665, Some(1000)), Some(34));
        assert_eq!(discount_percentage(0, Some(1)), Some(100));
        assert_eq!(discount_percentage(99_999, Some(100_000)), None);
    }

    #[test]
    fn ac4_rating_average_is_null_when_count_is_zero() {
        assert_eq!(rating_average(Some(4.5), 0), None);
        assert_eq!(rating_average(None, 0), None);
        assert_eq!(rating_average(Some(4.5), 3), Some(4.5));
    }
}
