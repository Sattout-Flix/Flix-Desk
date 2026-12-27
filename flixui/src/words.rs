//! The words of the window, read from where the page has them: the `ar: {…}`
//! and `en: {…}` tables of app.js and the panel-*.js files. Words, and the
//! functions that only put what they are given in a sentence (`n => \`${n} …\``),
//! kept with a mark where each goes; any other function (`n => n === 1 ? 'a day' : …`)
//! is kept as it is written and worked out when it is asked for (`say`).
use std::collections::HashMap;

/// Each key with its Arabic and its English.
#[derive(Default, Clone)]
pub struct Words {
    all: HashMap<String, [Option<String>; 2]>,
    /// The functions that choose their words, as they are written.
    chosen: HashMap<String, [Option<String>; 2]>,
    /// The lists of words the files have, as `const THANKS = [['…', '…'], …]`, by name.
    lists: HashMap<String, Vec<Vec<String>>>,
}

impl Words {
    pub fn from_js(sources: &[&str]) -> Words {
        let mut all: HashMap<String, [Option<String>; 2]> = HashMap::new();
        let mut chosen: HashMap<String, [Option<String>; 2]> = HashMap::new();
        // A checkout may end its lines as Windows does.
        let sources: Vec<String> = sources.iter().map(|s| s.replace("\r\n", "\n")).collect();
        for src in &sources {
            // Notchi's words, whose names would clash with those of other pages, are
            // put under "o.", as panel-notch.js does when it is read.
            let notch = src.contains("const NOTCH_TEXT");
            for (lang, at) in [("ar", 0usize), ("en", 1usize)] {
                for start in tables(src, lang) {
                    let read = read_entries(src, start);
                    let named = |k: String| if notch && !k.starts_with("notch") && !k.starts_with("o.") { format!("o.{k}") } else { k };
                    for (k, v) in read.words {
                        all.entry(named(k)).or_default()[at] = Some(v);
                    }
                    for (k, v) in read.chosen {
                        chosen.entry(named(k)).or_default()[at] = Some(v);
                    }
                }
            }
        }
        let lists = sources.iter().flat_map(|src| lists_in(src).into_iter().chain(records_in(src))).collect();
        Words { all, chosen, lists }
    }

    /// The word or sentence with what goes in it, functions that choose their words too;
    /// numbers are given as they are written.
    pub fn say(&self, key: &str, en: bool, args: &[&str]) -> Option<String> {
        if let Some(w) = self.get(key, en) {
            return Some(Words::fill(w, args));
        }
        let code: Vec<char> = self.chosen.get(key)?[en as usize].as_ref()?.chars().collect();
        Some(work_out(&code, args)?.text)
    }

    /// All the keys, for those that look whether each has its words.
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.all.keys().chain(self.chosen.keys()).map(String::as_str)
    }

    /// A list of rows of words, as the files have it; empty when none is so named.
    pub fn list(&self, name: &str) -> &[Vec<String>] {
        self.lists.get(name).map_or(&[], Vec::as_slice)
    }

    /// The word in Arabic or English, if the page has it.
    pub fn get(&self, key: &str, en: bool) -> Option<&str> {
        self.all.get(key)?[en as usize].as_deref()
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
        self.all.len() + self.chosen.len()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty() && self.chosen.is_empty()
    }
}

/// The `const NAME = [[…], …]` of a file whose rows are only words; or `['…', …]`, a row each.
fn lists_in(src: &str) -> Vec<(String, Vec<Vec<String>>)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(p) = src[from..].find("const ") {
        let at = from + p + 6;
        from = at;
        let c: Vec<char> = src[at..].chars().take(20000).collect();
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
        let Some(body) = rest[name.len()..].strip_prefix(" = {").and_then(|b| b.strip_prefix("\r\n").or(b.strip_prefix('\n'))) else { continue };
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
            // \u200e and the like, as in the quoted words.
            '\\' => {
                *i += 1;
                out.push(escaped(c, i)?);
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

/// A value while a function of the page's words is worked out.
#[derive(Clone, Debug, Default)]
struct Said {
    text: String,
    number: Option<f64>,
    truth: bool,
}

impl Said {
    fn words(text: String) -> Said {
        Said { truth: !text.is_empty(), text, number: None }
    }

    /// What the function is given: a number too, if it is written as one; its text stays as given.
    fn given(text: &str) -> Said {
        match text.parse::<f64>() {
            Ok(n) => Said { text: text.into(), number: Some(n), truth: n != 0.0 && !n.is_nan() },
            Err(_) => Said::words(text.into()),
        }
    }

    fn truth(on: bool) -> Said {
        Said { text: on.to_string(), number: None, truth: on }
    }
}

/// What `(a, b) => …` gives for these: words, sentences, what is given, joined with +,
/// compared, and chosen with ? and :. Nothing when it does anything else.
fn work_out(c: &[char], args: &[&str]) -> Option<Said> {
    let mut i = 0;
    let mut names: Vec<(String, Said)> = Vec::new();
    let many = c.first() == Some(&'(');
    if many {
        i += 1;
    }
    loop {
        skip_blank(c, &mut i);
        if many && c.get(i) == Some(&')') {
            i += 1;
            break;
        }
        let name = name_at(c, &mut i)?;
        let value = args.get(names.len()).map_or(Said::default(), |a| Said::given(a));
        names.push((name, value));
        if !many {
            break;
        }
        skip_blank(c, &mut i);
        if c.get(i) == Some(&',') {
            i += 1;
        }
    }
    skip_blank(c, &mut i);
    if c.get(i..i + 2)? != ['=', '>'] {
        return None;
    }
    i += 2;
    let said = choice(c, &mut i, &names)?;
    skip_blank(c, &mut i);
    (i >= c.len()).then_some(said)
}

fn name_at(c: &[char], i: &mut usize) -> Option<String> {
    let from = *i;
    while *i < c.len() && (c[*i].is_alphanumeric() || matches!(c[*i], '_' | '$')) {
        *i += 1;
    }
    (*i > from).then(|| c[from..*i].iter().collect())
}

/// `a ? b : c`, or only a.
fn choice(c: &[char], i: &mut usize, names: &[(String, Said)]) -> Option<Said> {
    let asked = compared(c, i, names)?;
    skip_blank(c, i);
    if c.get(*i) != Some(&'?') {
        return Some(asked);
    }
    *i += 1;
    let yes = choice(c, i, names)?;
    skip_blank(c, i);
    if c.get(*i) != Some(&':') {
        return None;
    }
    *i += 1;
    let no = choice(c, i, names)?;
    Some(if asked.truth { yes } else { no })
}

/// `a === b`, `a < b` and the like, or only a.
fn compared(c: &[char], i: &mut usize, names: &[(String, Said)]) -> Option<Said> {
    let a = joined(c, i, names)?;
    skip_blank(c, i);
    let Some(sign) = ["===", "!==", "<=", ">=", "<", ">"].into_iter().find(|s| c[*i..].iter().take(s.len()).copied().eq(s.chars())) else {
        return Some(a);
    };
    *i += sign.len();
    let b = joined(c, i, names)?;
    Some(Said::truth(match (sign, a.number, b.number) {
        ("===", Some(x), Some(y)) => x == y,
        ("!==", Some(x), Some(y)) => x != y,
        ("===", None, None) => a.text == b.text,
        ("!==", None, None) => a.text != b.text,
        ("===", ..) => false,
        ("!==", ..) => true,
        ("<=", Some(x), Some(y)) => x <= y,
        (">=", Some(x), Some(y)) => x >= y,
        ("<", Some(x), Some(y)) => x < y,
        (">", Some(x), Some(y)) => x > y,
        _ => return None,
    }))
}

/// Words and what is given, one after the other: `n + ' days'`.
fn joined(c: &[char], i: &mut usize, names: &[(String, Said)]) -> Option<Said> {
    let mut all = one(c, i, names)?;
    loop {
        skip_blank(c, i);
        if c.get(*i) != Some(&'+') {
            return Some(all);
        }
        *i += 1;
        let next = one(c, i, names)?;
        // Two numbers would be added up, which no sentence of the page does.
        if all.number.is_some() && next.number.is_some() {
            return None;
        }
        all = Said::words(all.text + &next.text);
    }
}

/// A word in quotes, a sentence in backticks, a number, a name, or something in brackets.
fn one(c: &[char], i: &mut usize, names: &[(String, Said)]) -> Option<Said> {
    skip_blank(c, i);
    match *c.get(*i)? {
        '\'' | '"' => string(c, i).map(Said::words),
        '(' => {
            *i += 1;
            let inside = choice(c, i, names)?;
            skip_blank(c, i);
            if c.get(*i) != Some(&')') {
                return None;
            }
            *i += 1;
            Some(inside)
        }
        '`' => {
            *i += 1;
            let mut out = String::new();
            loop {
                match *c.get(*i)? {
                    '`' => {
                        *i += 1;
                        return Some(Said::words(out));
                    }
                    '\\' => {
                        *i += 1;
                        out.push(escaped(c, i)?);
                    }
                    '$' if c.get(*i + 1) == Some(&'{') => {
                        *i += 2;
                        out += &choice(c, i, names)?.text;
                        skip_blank(c, i);
                        if c.get(*i) != Some(&'}') {
                            return None;
                        }
                        *i += 1;
                    }
                    ch => {
                        out.push(ch);
                        *i += 1;
                    }
                }
            }
        }
        ch if ch.is_ascii_digit() => {
            let from = *i;
            while c.get(*i).is_some_and(|d| d.is_ascii_digit() || *d == '.') {
                *i += 1;
            }
            Some(Said::given(&c[from..*i].iter().collect::<String>()))
        }
        _ => {
            let name = name_at(c, i)?;
            names.iter().find(|n| n.0 == name).map(|n| n.1.clone())
        }
    }
}

/// The letter after a backslash, \u200e and the like too; `i` after it.
fn escaped(c: &[char], i: &mut usize) -> Option<char> {
    let e = *c.get(*i)?;
    *i += 1;
    Some(match e {
        'n' => '\n',
        't' => '\t',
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
            char::from_u32(u32::from_str_radix(&hex, 16).ok()?)?
        }
        other => other,
    })
}

/// What of these files the window could not show: keys whose words cannot be read, keys
/// that only one language has, tables that were given up before their end; the same for icons.
pub fn unread(sources: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    for src in sources {
        let src = &src.replace("\r\n", "\n");
        for lang in ["ar", "en"] {
            for start in tables(src, lang) {
                let read = read_entries(src, start);
                out.extend(read.unread.iter().map(|k| format!("{lang}: {k}")));
                if !read.whole {
                    let last = read.words.last().map_or("", |w| w.0.as_str());
                    out.push(format!("{lang}: the table ends too soon, after {last}"));
                }
            }
        }
        for (at, _) in src.match_indices("ICON = {") {
            let read = read_entries(src, at + 7);
            out.extend(read.unread.iter().chain(read.chosen.iter().map(|c| &c.0)).map(|k| format!("icon: {k}")));
            if !read.whole {
                out.push("icon: the table ends too soon".into());
            }
            out.extend(read.words.iter().filter(|(_, v)| !v.starts_with('<')).map(|(k, _)| format!("icon: {k} is no drawing")));
        }
    }
    let words = Words::from_js(sources);
    for k in words.keys() {
        for (en, lang) in [(false, "ar"), (true, "en")] {
            if words.say(k, en, &["1", "1", "1"]).is_none() {
                out.push(format!("{k}: no {lang}"));
            }
        }
    }
    out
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
    read_entries(src, start).words
}

/// An object of the page as it was read.
#[derive(Default)]
struct Entries {
    words: Vec<(String, String)>,
    /// Functions that choose their words, as written.
    chosen: Vec<(String, String)>,
    /// Keys whose value is neither: nothing can be shown for them.
    unread: Vec<String>,
    /// Read to the brace that ends it, not given up before.
    whole: bool,
}

fn read_entries(src: &str, start: usize) -> Entries {
    let c: Vec<char> = src[start..].chars().collect();
    let mut out = Entries::default();
    let mut i = 1;
    loop {
        skip_blank(&c, &mut i);
        match c.get(i) {
            None => break,
            Some('}') => {
                out.whole = true;
                break;
            }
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
                    out.words.push((key, v));
                    continue;
                }
            }
        }
        i = from;
        if let Some(v) = sentence(&c, &mut i) {
            skip_blank(&c, &mut i);
            if matches!(c.get(i), Some(',' | '}')) {
                out.words.push((key, v));
                continue;
            }
        }
        i = from;
        if !pass_value(&c, &mut i) {
            out.unread.push(key);
            break;
        }
        // Tried with a few numbers: what cannot be worked out is not taken for words.
        if ["1", "2", "7", "40"].iter().all(|n| work_out(&c[from..i], &[n, n, n]).is_some()) {
            out.chosen.push((key, c[from..i].iter().collect::<String>().trim_end().to_string()));
        } else {
            out.unread.push(key);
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
        out.push(escaped(c, i)?);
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
pub(crate) mod tests {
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
    fn reads_records_with_any_line_ends() {
        for end in ["\n", "\r\n"] {
            let js = ["const METHODS = {", "  mwl: { id: 3, ar: \"رابطة\", en: \"League\", fajr: 18 },", "};"].join(end);
            assert_eq!(Words::from_js(&[&js]).list("METHODS"), &[vec!["mwl".to_string(), "رابطة".into(), "League".into()]]);
        }
    }

    #[test]
    fn long_files_in_arabic_are_cut_between_letters() {
        for pad in ["", "x"] {
            Words::from_js(&[&format!("const {pad}A = {}", "ع".repeat(15000))]);
        }
    }

    #[test]
    fn reads_sentences() {
        let w = Words::from_js(&["const T = { ar: { n: n => `${n} عنصر`, two: (a, b) => `${a} من ${b}`, odd: n => n > 1 ? 'a' : 'b', after: 'x' }, en: {} };"]);
        assert_eq!(Words::fill(w.get("n", false).unwrap(), &["6"]), "6 عنصر");
        assert_eq!(Words::fill(w.get("two", false).unwrap(), &["1", "3"]), "1 من 3");
        // Those that choose their words are worked out.
        assert_eq!(w.get("odd", false), None);
        assert_eq!(w.say("odd", false, &["2"]).unwrap(), "a");
        assert_eq!(w.say("odd", false, &["1"]).unwrap(), "b");
        assert_eq!(w.say("two", false, &["1", "3"]).unwrap(), "1 من 3");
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
        assert_eq!(w.say("sec", false, &["15"]).unwrap(), "15 ثانية");
        assert_eq!(w.say("min", true, &["1"]).unwrap(), "minute");
        assert_eq!(w.say("min", true, &["1.5"]).unwrap(), "1.5 minutes");
    }

    /// The page's scripts, as src/native.rs gives them to the window.
    pub(crate) fn page() -> Vec<String> {
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../ui");
        let mut files: Vec<_> = std::fs::read_dir(&ui).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "js")).collect();
        files.sort();
        files.extend(["desk/looks.js", "desk/prayer.js", "control/icons.js"].map(|f| ui.join(f)));
        files.iter().map(|p| std::fs::read_to_string(p).unwrap()).collect()
    }

    /// Whoever adds a text or an icon to ui/ in a way this window cannot read learns it here.
    #[test]
    fn every_word_and_icon_of_the_page_is_read() {
        let all = page();
        let sources: Vec<&str> = all.iter().map(String::as_str).collect();
        assert_eq!(unread(&sources), Vec::<String>::new());
        let w = Words::from_js(&sources);
        assert!(w.len() > 1000, "only {} words", w.len());
        let say = |k: &str, en: bool, n: &str| w.say(k, en, &[n]).unwrap();
        assert_eq!([say("m.days", false, "1"), say("m.days", false, "2"), say("m.days", false, "3")], ["يوم", "يومان", "3 أيام"]);
        assert_eq!([say("m.days", true, "1"), say("m.days", true, "3")], ["1 day", "3 days"]);
        assert_eq!([say("m.hours", false, "10"), say("m.hours", false, "11")], ["10 ساعات", "11 ساعة"]);
        assert_eq!([say("m.age", false, "12"), say("m.age", true, "12")], ["معك منذ 12 يومًا", "With you for 12 days"]);
        assert_eq!(w.say("k.khatma.note", false, &["40", "0"]).unwrap(), "وصلت 40٪");
        assert_eq!(w.say("k.khatma.note", true, &["40", "2"]).unwrap(), "40% done · 2 completed before");
        assert_eq!(say("up.new", false, "2.10.0"), "يوجد تحديث جديد: \u{200e}2.10.0\u{200e}");
        for k in ["k.joined", "m.own", "o.remind.how", "o.rh.true"] {
            assert!(w.get(k, true).is_some() && w.get(k, false).is_some(), "{k}");
        }
        assert_eq!(w.list("METHODS").len(), 13);
        // One icon each, drawn with something.
        for k in icons_from_js(&sources) {
            assert!(!crate::dom::svg_of("0 0 24 24", &k.1).shapes.is_empty() || k.1.contains("<g"), "{}", k.0);
        }
    }

    /// What cannot be read is told, not passed over.
    #[test]
    fn tells_what_it_cannot_read() {
        assert_eq!(unread(&["const T = { ar: { a: 'x', b: other(1) }, en: { a: 'x', b: 'y' } };"]), ["ar: b", "b: no ar"]);
        assert_eq!(unread(&["const T = { ar: { a: 'x' }, en: {} };"]), ["a: no en"]);
        assert_eq!(unread(&["const X_ICON = { a: '<path d=\"M0 0h1\"/>', b: 5 };"]), ["icon: b"]);
    }

    /// The numbers written out in Rust say what the page says.
    #[test]
    fn numbers_are_said_as_the_page_says_them() {
        let all = page();
        let w = Words::from_js(&all.iter().map(String::as_str).collect::<Vec<_>>());
        for en in [false, true] {
            for n in [1, 2, 3, 5, 10, 15, 30] {
                assert_eq!(w.say("min", en, &[&n.to_string()]).unwrap(), crate::pages::minutes(en, n));
            }
        }
    }
}
