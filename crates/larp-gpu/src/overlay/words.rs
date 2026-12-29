//! The words of the panels over the picture in the language the launcher is in (`LARP_LANGUAGE`, English without one).
//!
//! What a panel says is written in English where it is made, and read back in English by its painter; the painter asks here
//! last, as it draws. A text there is no translation of stays English. The tables are written by `scripts/overlay-words.mjs`.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

/// The shortest text that may be the beginning of a longer one: the menus' text grid has room for two lines of a description only.
const CUT_SHORT: usize = 90;

static TABLES: [(&str, &str); 15] = [
    ("ar", include_str!("words/ar.txt")),
    ("de", include_str!("words/de.txt")),
    ("es", include_str!("words/es.txt")),
    ("fr", include_str!("words/fr.txt")),
    ("it", include_str!("words/it.txt")),
    ("ja", include_str!("words/ja.txt")),
    ("ko", include_str!("words/ko.txt")),
    ("pl", include_str!("words/pl.txt")),
    ("pt-BR", include_str!("words/pt-BR.txt")),
    ("pt-PT", include_str!("words/pt-PT.txt")),
    ("ru", include_str!("words/ru.txt")),
    ("tr", include_str!("words/tr.txt")),
    ("vi", include_str!("words/vi.txt")),
    ("zh-CN", include_str!("words/zh-CN.txt")),
    ("zh-TW", include_str!("words/zh-TW.txt")),
];

struct Table {
    /// By the English text.
    exact: HashMap<&'static str, &'static str>,
    /// Those with values in them (`{0}`), the longest first.
    patterns: Vec<(&'static str, &'static str)>,
    /// The long texts in order, to find one by its beginning.
    long: Vec<&'static str>,
}

impl Table {
    fn read(text: &'static str) -> Self {
        let mut table = Self { exact: HashMap::new(), patterns: Vec::new(), long: Vec::new() };
        for (english, own) in text.lines().filter_map(|line| line.split_once('\t')) {
            if english.contains("{0}") {
                table.patterns.push((english, own));
            } else {
                if english.len() > CUT_SHORT {
                    table.long.push(english);
                }
                table.exact.insert(english, own);
            }
        }
        table.patterns.sort_by_key(|(english, _)| std::cmp::Reverse(english.len()));
        table.long.sort_unstable();
        table
    }

    /// The whole of a text the grid cut short.
    fn whole(&self, text: &str) -> Option<&'static str> {
        if text.len() < CUT_SHORT {
            return None;
        }
        let at = self.long.partition_point(|long| *long < text);
        self.long.get(at).copied().filter(|long| long.starts_with(text))
    }

    fn find(&self, text: &str, deep: bool) -> Option<Cow<'static, str>> {
        if let Some(own) = self.exact.get(text) {
            return Some(Cow::Borrowed(own));
        }
        if let Some(own) = self.whole(text).and_then(|whole| self.exact.get(whole)) {
            return Some(Cow::Borrowed(own));
        }
        let (own, values) = self.patterns.iter().find_map(|(english, own)| values(english, text).map(|values| (*own, values)))?;
        let mut said = own.to_owned();
        for (i, value) in values.iter().enumerate() {
            let value = if deep { self.find(value, false) } else { None }.unwrap_or(Cow::Borrowed(""));
            let value = if value.is_empty() { values[i] } else { &value };
            said = said.replace(&format!("{{{i}}}"), value);
        }
        Some(Cow::Owned(said))
    }
}

/// What stands in `text` for the `{0}`, `{1}` … of `pattern`, if that is what it says.
fn values<'a>(pattern: &str, text: &'a str) -> Option<Vec<&'a str>> {
    let mut fixed = Vec::new();
    let mut rest = pattern;
    for i in 0.. {
        let Some((before, after)) = rest.split_once(&format!("{{{i}}}")) else { break };
        fixed.push(before);
        rest = after;
    }
    let mut left = text.strip_prefix(*fixed.first()?)?.strip_suffix(rest)?;
    let mut found = Vec::with_capacity(fixed.len());
    for between in &fixed[1..] {
        let (value, after) = left.split_once(between)?;
        found.push(value);
        left = after;
    }
    found.push(left);
    found.iter().all(|value| !value.trim().is_empty()).then_some(found)
}

fn table_of(tag: &str) -> Option<&'static Table> {
    static READ: [OnceLock<Table>; TABLES.len()] = [const { OnceLock::new() }; TABLES.len()];
    let tag = tag.trim().replace('_', "-");
    let at = TABLES.iter().position(|(name, _)| name.eq_ignore_ascii_case(&tag)).or_else(|| {
        // "pt" is Brazil's and "zh" the mainland's; of the others the country does not count.
        let name = match tag.split('-').next().unwrap_or("").to_ascii_lowercase().as_str() {
            "pt" => "pt-BR".to_owned(),
            "zh" => "zh-CN".to_owned(),
            other => other.to_owned(),
        };
        TABLES.iter().position(|(is, _)| *is == name)
    })?;
    Some(READ[at].get_or_init(|| Table::read(TABLES[at].1)))
}

#[cfg(test)]
thread_local! {
    static ASKED: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

fn table() -> Option<&'static Table> {
    #[cfg(test)]
    if let Some(tag) = ASKED.get() {
        return table_of(tag);
    }
    static CHOSEN: OnceLock<Option<&'static Table>> = OnceLock::new();
    *CHOSEN.get_or_init(|| table_of(&std::env::var("LARP_LANGUAGE").ok()?))
}

/// `text` in the player's language, or as it is.
pub(crate) fn tr(text: &str) -> Cow<'_, str> {
    let Some(table) = table() else {
        // English has no table; the whole of a description is a key of any other.
        return table_of("pt-BR").filter(|_| text.len() >= CUT_SHORT).and_then(|t| t.whole(text)).map_or(Cow::Borrowed(text), Cow::Borrowed);
    };
    match table.find(text, true) {
        Some(own) => own,
        None => Cow::Borrowed(text),
    }
}

#[cfg(test)]
pub(crate) fn in_language<R>(tag: &'static str, f: impl FnOnce() -> R) -> R {
    let was = ASKED.replace(Some(tag));
    let said = f();
    ASKED.set(was);
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_is_said_in_the_language_asked_for_and_stays_english_without_one() {
        assert_eq!(tr("Picture"), "Picture");
        assert_eq!(in_language("pt-BR", || tr("Picture").into_owned()), "Imagem");
        assert_eq!(in_language("pt_br", || tr("Picture").into_owned()), "Imagem");
        assert_eq!(in_language("de-AT", || tr("Picture").into_owned()), "Bild");
        assert_eq!(in_language("en", || tr("Picture").into_owned()), "Picture");
        assert_eq!(in_language("pt-BR", || tr("RTX 5070").into_owned()), "RTX 5070");
    }

    #[test]
    fn values_stand_where_the_translation_has_them_and_are_translated_too() {
        let said = in_language("pt-BR", || tr("GPU (96% busy) - enable Frame Gen or lower DLSS mode").into_owned());
        assert_eq!(said, "Placa de vídeo (96% em uso) - ligue o Frame Generation ou baixe o modo do DLSS");
        assert_eq!(in_language("pt-BR", || tr("default (off)").into_owned()), "padrão (desativado)");
        assert_eq!(in_language("pt-BR", || tr("default (1.5x)").into_owned()), "padrão (1.5x)");
        assert_eq!(values("a {0} b {1}", "a 1 b 2"), Some(vec!["1", "2"]));
        assert_eq!(values("a {0} b", "a  b"), None);
    }

    #[test]
    fn a_description_cut_short_is_found_by_its_beginning() {
        let table = table_of("pt-BR").unwrap();
        let long = *table.long.iter().max_by_key(|text| text.len()).unwrap();
        let mut cut = CUT_SHORT + 5;
        while !long.is_char_boundary(cut) {
            cut += 1;
        }
        assert_eq!(tr(&long[..cut]), long);
        assert_eq!(in_language("pt-BR", || tr(&long[..cut]).into_owned()), table.exact[long]);
    }

    #[test]
    fn every_language_names_the_pages_and_keeps_every_value() {
        for (tag, text) in TABLES {
            for page in ["Picture", "HDR & FX", "Untested", "Controls", "Native", "Takes effect at once."] {
                assert_ne!(in_language(tag, || tr(page).into_owned()), page, "{tag}");
            }
            for line in text.lines() {
                let (english, own) = line.split_once('\t').unwrap_or_else(|| panic!("{tag}: {line}"));
                // The reason a change waits is the renderer's own business: the translations leave it out.
                if !english.starts_with("Takes effect at the next start") {
                    for value in ["{0}", "{1}", "{2}"] {
                        assert_eq!(english.contains(value), own.contains(value), "{tag}: {line}");
                    }
                }
            }
        }
    }
}
