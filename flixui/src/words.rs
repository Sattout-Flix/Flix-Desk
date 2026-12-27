//! The words of the window, read from where the page has them: the `ar: {…}`
//! and `en: {…}` tables of app.js and the panel-*.js files. Words, and the
//! functions that only put what they are given in a sentence (`n => \`${n} …\``),
//! kept with a mark where each goes; any other function is left to Rust.
use std::collections::HashMap;

/// Each key with its Arabic and its English.
#[derive(Default, Clone)]
pub struct Words {
    all: HashMap<String, [String; 2]>,
    /// The lists of words the files have, as `const THANKS = [['…', '…'], …]`, by name.
    lists: HashMap<String, Vec<Vec<String>>>,
}

impl Words {
    pub fn from_js(sources: &[&str]) -> Words {
        let mut all: HashMap<String, [String; 2]> = HashMap::new();
        for src in sources {
            // Notchi's words, whose names would clash with those of other pages, are
            // put under "o.", as panel-notch.js does when it is read.
            let notch = src.contains("const NOTCH_TEXT");
            for (lang, at) in [("ar", 0usize), ("en", 1usize)] {
                for start in tables(src, lang) {
                    for (k, v) in entries(src, start) {
                        let k = if notch && !k.starts_with("notch") && !k.starts_with("o.") { format!("o.{k}") } else { k };
                        all.entry(k).or_default()[at] = v;
                    }
                }
            }
        }
        let lists = sources.iter().flat_map(|src| lists_in(src).into_iter().chain(records_in(src))).collect();
        Words { all, lists }
    }

    /// A list of rows of words, as the files have it; empty when none is so named.
    pub fn list(&self, name: &str) -> &[Vec<String>] {
        self.lists.get(name).map_or(&[], Vec::as_slice)
    }

    /// The word in Arabic or English, if the page has it.
    pub fn get(&self, key: &str, en: bool) -> Option<&str> {
        let w = self.all.get(key)?;
        let s = &w[en as usize];
        (!s.is_empty()).then_some(s.as_str())
    }

    /// A sentence with what goes in it, in place of its marks.
    pub fn fill(sentence: &str, args: &[&str]) -> String {
        let mut out = String::with_capacity(sentence.len());
        let mut chars = sentence.chars();
        while let Some(c) = chars.next() {
            if c == MARK {
                let i = chars.next().and_then(|d| d.to_digit(10)).unwrap_or(0) as usize;
                out.push_str(args.get(i).copied().unwrap_or(""));
            } else {
                out.push(c);
            }
        }
        out
    }

    pub fn len(&self) -> usize {
        self.all.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty()
    }
}

/// The `const NAME = [[…], …]` of a file whose rows are only words; or `['…', …]`, a row each.
fn lists_in(src: &str) -> Vec<(String, Vec<Vec<String>>)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(p) = src[from..].find("const ") {
        let at = from + p + 6;
        from = at;
        let c: Vec<char> = src[at..src.len().min(at + 20000)].chars().collect();
        let mut i = 0;
        let name: String = c.iter().take_while(|ch| ch.is_alphanumeric() || **ch == '_').collect();
        i += name.chars().count();
        skip_blank(&c, &mut i);
        if name.is_empty() || c.get(i) != Some(&'=') {
            continue;
        }
        i += 1;
        skip_blank(&c, &mut i);
        if c.get(i) != Some(&'[') {
            continue;
        }
        i += 1;
        let mut rows = Vec::new();
        let whole = loop {
            skip_blank(&c, &mut i);
            match c.get(i) {
                Some(']') => break !rows.is_empty(),
                Some(',') => i += 1,
                // A list of words: each a row of one.
                Some('\'' | '"') => match string(&c, &mut i) {
                    Some(w) => rows.push(vec![w]),
                    None => break false,
                },
                Some('[') => {
                    i += 1;
                    let mut row = Vec::new();
                    let ok = loop {
                        skip_blank(&c, &mut i);
                        match c.get(i) {
                            Some(']') => {
                                i += 1;
                                break true;
                            }
                            Some(',') => i += 1,
                            Some('\'' | '"') => match string(&c, &mut i) {
                                Some(w) => row.push(w),
                                None => break false,
                            },
                            // Numbers and true or false, as they are written.
                            Some(ch) if ch.is_ascii_digit() || *ch == '-' || *ch == '.' || ch.is_ascii_lowercase() => {
                                let from = i;
                                while i < c.len() && (c[i].is_ascii_alphanumeric() || matches!(c[i], '.' | '-')) {
                                    i += 1;
                                }
                                row.push(c[from..i].iter().collect());
                            }
                            _ => break false,
                        }
                    };
                    if !ok {
                        break false;
                    }
                    rows.push(row);
                }
                _ => break false,
            }
        };
        if whole {
            out.push((name, rows));
        }
    }
    out
}

/// The `const NAME = {` of a file whose lines are each `key: { …, ar: "…", en: "…", … },`:
/// a row each, of the key and its two names.
fn records_in(src: &str) -> Vec<(String, Vec<Vec<String>>)> {
    let mut out = Vec::new();
    for (at, _) in src.match_indices("const ") {
        let rest = &src[at + 6..];
        let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
        let Some(body) = rest[name.len()..].strip_prefix(" = {\n") else { continue };
        let mut rows = Vec::new();
        for line in body.lines() {
            let line = line.trim();
            if line.starts_with('}') {
                break;
            }
            let Some((key, fields)) = line.split_once(": {") else { break };
            let field = |k: &str| {
                let from = fields.find(&format!("{k}: \""))? + k.len() + 3;
                Some(fields[from..from + fields[from..].find('"')?].to_string())
            };
            match (field("ar"), field("en")) {
                (Some(ar), Some(en)) if key.chars().all(|c| c.is_alphanumeric() || c == '_') => rows.push(vec![key.to_string(), ar, en]),
                _ => break,
            }
        }
        if !rows.is_empty() {
            out.push((name, rows));
        }
    }
    out
}

/// Where what a function is given goes in its sentence: then the number of which.
const MARK: char = '\u{1}';

/// A function that only puts what it is given in a sentence: the sentence, with marks.
fn sentence(c: &[char], i: &mut usize) -> Option<String> {
    let mut names: Vec<String> = Vec::new();
    let name = |c: &[char], i: &mut usize| -> Option<String> {
        let from = *i;
        while *i < c.len() && (c[*i].is_alphanumeric() || matches!(c[*i], '_' | '$')) {
            *i += 1;
        }
        (*i > from).then(|| c[from..*i].iter().collect())
    };
    if c.get(*i) == Some(&'(') {
        *i += 1;
        loop {
            skip_blank(c, i);
            if c.get(*i) == Some(&')') {
                *i += 1;
                break;
            }
            names.push(name(c, i)?);
            skip_blank(c, i);
            if c.get(*i) == Some(&',') {
                *i += 1;
            }
        }
    } else {
        names.push(name(c, i)?);
    }
    skip_blank(c, i);
    if c.get(*i) != Some(&'=') || c.get(*i + 1) != Some(&'>') {
        return None;
    }
    *i += 2;
    skip_blank(c, i);
    if c.get(*i) != Some(&'`') {
        return None;
    }
    *i += 1;
    let mut out = String::new();
    loop {
        match *c.get(*i)? {
            '`' => {
                *i += 1;
                return Some(out);
            }
            // \u200e and the like, as in the quoted words; any other letter as it is.
            '\\' if c.get(*i + 1) == Some(&'u') => {
                *i += 2;
                let hex: String = if c.get(*i) == Some(&'{') {
                    let end = c[*i..].iter().position(|&x| x == '}')? + *i;
                    let h = c[*i + 1..end].iter().collect();
                    *i = end + 1;
                    h
                } else {
                    let h = c.get(*i..*i + 4)?.iter().collect();
                    *i += 4;
                    h
                };
                out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
            }
            '\\' => {
                out.push(*c.get(*i + 1)?);
                *i += 2;
            }
            '$' if c.get(*i + 1) == Some(&'{') => {
                let end = (*i + 2..c.len()).find(|&j| c[j] == '}')?;
                let inside: String = c[*i + 2..end].iter().collect();
                let at = names.iter().position(|n| *n == inside.trim())?;
                out.push(MARK);
                out.push(char::from_digit(at as u32, 10)?);
                *i = end + 1;
            }
            ch => {
                out.push(ch);
                *i += 1;
            }
        }
    }
}

/// The icons of the page: the `ICON = {…}` of app.js and the `…_ICON = {…}` of
/// the panel-*.js files, each the inside of an svg.
pub fn icons_from_js(sources: &[&str]) -> HashMap<String, String> {
    let mut out = HashMap::new();
    for src in sources {
        let mut from = 0;
        while let Some(p) = src[from..].find("ICON = {") {
            let at = from + p;
            from = at + 8;
            let before = src[..at].chars().last();
            if before.is_some_and(|c| c.is_alphanumeric() && c != '_') {
                continue;
            }
            // The icons of the program's own windows (control/icons.js), whose names are those of pages too.
            if src[..at].ends_with("PC_") {
                out.extend(entries(src, at + 7).into_iter().map(|(k, v)| (format!("pc:{k}"), v)));
            } else {
                out.extend(entries(src, at + 7));
            }
        }
    }
    out
}

/// Where each `lang: {` table begins: at its brace.
fn tables(src: &str, lang: &str) -> Vec<usize> {
    let b = src.as_bytes();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(p) = src[from..].find(lang) {
        let at = from + p;
        from = at + lang.len();
        // A word of its own: not the end of another name.
        if at > 0 && (b[at - 1].is_ascii_alphanumeric() || b[at - 1] == b'_' || b[at - 1] == b'.') {
            continue;
        }
        let mut i = at + lang.len();
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if b.get(i) != Some(&b':') {
            continue;
        }
        i += 1;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if b.get(i) == Some(&b'{') {
            out.push(i);
        }
    }
    out
}

/// The entries of the object whose brace is at `start` that are words.
fn entries(src: &str, start: usize) -> Vec<(String, String)> {
    let c: Vec<char> = src[start..].chars().collect();
    let mut out = Vec::new();
    let mut i = 1;
    loop {
        skip_blank(&c, &mut i);
        match c.get(i) {
            None | Some('}') => break,
            Some(',') => {
                i += 1;
                continue;
            }
            _ => {}
        }
        // The key: a name, or a word in quotes.
        let key = match c[i] {
            '\'' | '"' => match string(&c, &mut i) {
                Some(k) => k,
                None => break,
            },
            _ => {
                let from = i;
                while i < c.len() && (c[i].is_alphanumeric() || matches!(c[i], '_' | '$')) {
                    i += 1;
                }
                if i == from {
                    break;
                }
                c[from..i].iter().collect()
            }
        };
        skip_blank(&c, &mut i);
        if c.get(i) != Some(&':') {
            break;
        }
        i += 1;
        skip_blank(&c, &mut i);
        // A word, when the value is only a string; else the value is passed over.
        let from = i;
        if matches!(c.get(i), Some('\'' | '"')) {
            if let Some(v) = string(&c, &mut i) {
                skip_blank(&c, &mut i);
                if matches!(c.get(i), Some(',' | '}')) {
                    out.push((key, v));
                    continue;
                }
            }
        }
        i = from;
        if let Some(v) = sentence(&c, &mut i) {
            skip_blank(&c, &mut i);
            if matches!(c.get(i), Some(',' | '}')) {
                out.push((key, v));
                continue;
            }
        }
        i = from;
        if !pass_value(&c, &mut i) {
            break;
        }
    }
    out
}

fn skip_blank(c: &[char], i: &mut usize) {
    loop {
        while *i < c.len() && c[*i].is_whitespace() {
            *i += 1;
        }
        if c.get(*i) == Some(&'/') && c.get(*i + 1) == Some(&'/') {
            while *i < c.len() && c[*i] != '\n' {
                *i += 1;
            }
        } else if c.get(*i) == Some(&'/') && c.get(*i + 1) == Some(&'*') {
            *i += 2;
            while *i + 1 < c.len() && !(c[*i] == '*' && c[*i + 1] == '/') {
                *i += 1;
            }
            *i += 2;
        } else {
            break;
        }
    }
}

/// A string in quotes at `i`, its escapes undone; `i` after it.
fn string(c: &[char], i: &mut usize) -> Option<String> {
    let q = c[*i];
    *i += 1;
    let mut out = String::new();
    while *i < c.len() {
        let ch = c[*i];
        *i += 1;
        if ch == q {
            return Some(out);
        }
        if ch != '\\' {
            out.push(ch);
            continue;
        }
        let e = *c.get(*i)?;
        *i += 1;
        match e {
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'u' => {
                let hex: String = if c.get(*i) == Some(&'{') {
                    let end = c[*i..].iter().position(|&x| x == '}')? + *i;
                    let h = c[*i + 1..end].iter().collect();
                    *i = end + 1;
                    h
                } else {
                    let h = c.get(*i..*i + 4)?.iter().collect();
                    *i += 4;
                    h
                };
                out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?);
            }
            other => out.push(other),
        }
    }
    None
}

/// Passes over a value of any kind, to the comma or brace that ends it.
fn pass_value(c: &[char], i: &mut usize) -> bool {
    let mut depth = 0i32;
    while *i < c.len() {
        match c[*i] {
            '\'' | '"' => {
                if string(c, i).is_none() {
                    return false;
                }
                continue;
            }
            '`' => {
                *i += 1;
                while *i < c.len() && c[*i] != '`' {
                    if c[*i] == '\\' {
                        *i += 1;
                    }
                    *i += 1;
                }
            }
            '(' | '[' | '{' => depth += 1,
            ')' | ']' => depth -= 1,
            '}' => {
                if depth == 0 {
                    return true;
                }
                depth -= 1;
            }
            ',' if depth == 0 => return true,
            _ => {}
        }
        *i += 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_lists() {
        let w = Words::from_js(&["const THANKS = [\n  ['A · B', 'ع', 'e'],\n  ['C', \"د\", 'f'],\n];\nconst NOT = [1, 2];"]);
        assert_eq!(w.list("THANKS").len(), 2);
        assert_eq!(w.list("THANKS")[0][0], "A · B");
        assert_eq!(w.list("THANKS")[1][1], "د");
        assert!(w.list("NOT").is_empty());
        let f = Words::from_js(&["const FONTS = ['Segoe UI', 'Arial'];"]);
        assert_eq!(f.list("FONTS"), &[vec!["Segoe UI".to_string()], vec!["Arial".to_string()]]);
    }

    #[test]
    fn reads_sentences() {
        let w = Words::from_js(&["const T = { ar: { n: n => `${n} عنصر`, two: (a, b) => `${a} من ${b}`, odd: n => n > 1 ? 'a' : 'b', after: 'x' }, en: {} };"]);
        assert_eq!(Words::fill(w.get("n", false).unwrap(), &["6"]), "6 عنصر");
        assert_eq!(Words::fill(w.get("two", false).unwrap(), &["1", "3"]), "1 من 3");
        assert_eq!(w.get("odd", false), None);
        assert_eq!(w.get("after", false), Some("x"));
    }

    #[test]
    fn reads_the_tables() {
        let js = r#"const T = { ar: { home: 'الرئيسية', 'home.eyebrow': 'شكل', sec: n => n + ' ثانية', x: "it's" }, en: { home: 'Home', min: n => n === 1 ? 'minute' : n + ' minutes', 'a.b': 'A\u200eB' } };"#;
        let w = Words::from_js(&[js]);
        assert_eq!(w.get("home", false), Some("الرئيسية"));
        assert_eq!(w.get("home", true), Some("Home"));
        assert_eq!(w.get("home.eyebrow", false), Some("شكل"));
        assert_eq!(w.get("x", false), Some("it's"));
        assert_eq!(w.get("a.b", true), Some("A\u{200e}B"));
        assert_eq!(w.get("sec", false), None);
        assert_eq!(w.get("min", true), None);
    }
}
