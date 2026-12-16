//! JSON tools: format, minify, sort keys, validate, path at a position, string escaping, comments and
//! JSON Lines. Values are copied from the source as written, so number digits, escapes, duplicate
//! names and the order of names stay as they were (sorting aside).

/// Deeper nesting is refused instead of overflowing the stack.
const MAX_DEPTH: usize = 512;
const INDENT: &str = "  ";

/// Why a text is not JSON, and where (byte offset).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub at: usize,
    pub what: &'static str,
}

impl Error {
    /// Line and column (from 1, in characters) of the place.
    pub fn line_col(&self, text: &str) -> (usize, usize) {
        let before = &text[..self.at.min(text.len())];
        let line = before.matches('\n').count() + 1;
        (line, before.rsplit('\n').next().unwrap_or("").chars().count() + 1)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Punct(u8),
    Str,
    Scalar,
}

#[derive(Clone, Copy, Debug)]
struct Token {
    kind: Kind,
    start: usize,
    end: usize,
}

struct Tokens {
    list: Vec<Token>,
    /// Byte ranges of comments.
    comments: Vec<(usize, usize)>,
}

fn is_number(s: &str) -> bool {
    let b = s.as_bytes();
    let mut i = usize::from(b.first() == Some(&b'-'));
    let digits = |i: &mut usize| {
        let from = *i;
        while b.get(*i).is_some_and(u8::is_ascii_digit) {
            *i += 1;
        }
        *i - from
    };
    let leading_zero = b.get(i) == Some(&b'0');
    let n = digits(&mut i);
    if n == 0 || (leading_zero && n > 1) {
        return false;
    }
    if b.get(i) == Some(&b'.') {
        i += 1;
        if digits(&mut i) == 0 {
            return false;
        }
    }
    if matches!(b.get(i), Some(b'e' | b'E')) {
        i += 1;
        i += usize::from(matches!(b.get(i), Some(b'+' | b'-')));
        if digits(&mut i) == 0 {
            return false;
        }
    }
    i == b.len()
}

fn tokens(text: &str) -> Result<Tokens, Error> {
    let b = text.as_bytes();
    let mut out = Tokens { list: Vec::new(), comments: Vec::new() };
    let mut i = if text.starts_with('\u{feff}') { 3 } else { 0 };
    while i < b.len() {
        let start = i;
        match b[i] {
            b' ' | b'\t' | b'\r' | b'\n' => i += 1,
            c @ (b'{' | b'}' | b'[' | b']' | b':' | b',') => {
                i += 1;
                out.list.push(Token { kind: Kind::Punct(c), start, end: i });
            }
            b'"' => {
                i += 1;
                loop {
                    match b.get(i) {
                        None | Some(b'\n') => return Err(Error { at: start, what: "the string is not closed" }),
                        Some(b'"') => break,
                        Some(b'\\') => match b.get(i + 1) {
                            Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => i += 2,
                            Some(b'u') if b.get(i + 2..i + 6).is_some_and(|h| h.iter().all(u8::is_ascii_hexdigit)) => i += 6,
                            _ => return Err(Error { at: i, what: "unknown escape in a string" }),
                        },
                        Some(&c) if c < 0x20 => return Err(Error { at: i, what: "control character in a string (use \\t or \\u....)" }),
                        Some(_) => i += 1,
                    }
                }
                i += 1;
                out.list.push(Token { kind: Kind::Str, start, end: i });
            }
            b'/' if b.get(i + 1) == Some(&b'/') => {
                i += text[i..].find('\n').unwrap_or(text.len() - i);
                out.comments.push((start, i));
            }
            b'/' if b.get(i + 1) == Some(&b'*') => {
                i += text[i + 2..].find("*/").map(|p| p + 4).ok_or(Error { at: start, what: "the comment is not closed" })?;
                out.comments.push((start, i));
            }
            _ => {
                while i < b.len() && !matches!(b[i], b' ' | b'\t' | b'\r' | b'\n' | b'{' | b'}' | b'[' | b']' | b':' | b',' | b'"' | b'/') {
                    i += 1;
                }
                let word = &text[start..i.max(start + 1).min(text.len())];
                if !(matches!(word, "true" | "false" | "null") || is_number(word)) {
                    let what = if word.starts_with('\'') { "strings need double quotes" } else { "not a JSON value" };
                    return Err(Error { at: start, what });
                }
                out.list.push(Token { kind: Kind::Scalar, start, end: i });
            }
        }
    }
    Ok(out)
}

/// A parsed value; every part is a byte range of the source.
#[derive(Debug)]
pub enum Value {
    Scalar(usize, usize),
    Array(usize, usize, Vec<Value>),
    Object(usize, usize, Vec<((usize, usize), Value)>),
}

impl Value {
    fn span(&self) -> (usize, usize) {
        match self {
            Value::Scalar(a, b) | Value::Array(a, b, _) | Value::Object(a, b, _) => (*a, *b),
        }
    }
}

struct Parser<'a> {
    list: &'a [Token],
    next: usize,
    len: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<Token> {
        self.list.get(self.next).copied()
    }

    fn take(&mut self, what: &'static str) -> Result<Token, Error> {
        let t = self.peek().ok_or(Error { at: self.len, what })?;
        self.next += 1;
        Ok(t)
    }

    /// After an item: `true` for another one, `false` at the closing sign.
    fn more(&mut self, close: u8) -> Result<bool, Error> {
        let what = if close == b'}' { "expected , or }" } else { "expected , or ]" };
        let t = self.take(what)?;
        match t.kind {
            Kind::Punct(c) if c == close => Ok(false),
            Kind::Punct(b',') => match self.peek() {
                Some(n) if n.kind == Kind::Punct(close) => Err(Error { at: t.start, what: "comma before the end" }),
                _ => Ok(true),
            },
            _ => Err(Error { at: t.start, what }),
        }
    }

    fn value(&mut self, depth: usize) -> Result<Value, Error> {
        let t = self.take("a value is missing")?;
        if depth > MAX_DEPTH {
            return Err(Error { at: t.start, what: "nested too deeply" });
        }
        match t.kind {
            Kind::Str | Kind::Scalar => Ok(Value::Scalar(t.start, t.end)),
            Kind::Punct(b'[') => {
                let mut items = Vec::new();
                let mut more = !matches!(self.peek(), Some(n) if n.kind == Kind::Punct(b']'));
                if !more {
                    self.next += 1;
                }
                while more {
                    items.push(self.value(depth + 1)?);
                    more = self.more(b']')?;
                }
                Ok(Value::Array(t.start, self.list[self.next - 1].end, items))
            }
            Kind::Punct(b'{') => {
                let mut items = Vec::new();
                let mut more = !matches!(self.peek(), Some(n) if n.kind == Kind::Punct(b'}'));
                if !more {
                    self.next += 1;
                }
                while more {
                    let name = self.take("a name is missing")?;
                    if name.kind != Kind::Str {
                        return Err(Error { at: name.start, what: "names need double quotes" });
                    }
                    let colon = self.take("expected :")?;
                    if colon.kind != Kind::Punct(b':') {
                        return Err(Error { at: colon.start, what: "expected :" });
                    }
                    items.push(((name.start, name.end), self.value(depth + 1)?));
                    more = self.more(b'}')?;
                }
                Ok(Value::Object(t.start, self.list[self.next - 1].end, items))
            }
            _ => Err(Error { at: t.start, what: "a value is missing" }),
        }
    }
}

/// Parse strict JSON.
pub fn parse(text: &str) -> Result<Value, Error> {
    let t = tokens(text)?;
    if let Some(&(at, _)) = t.comments.first() {
        return Err(Error { at, what: "JSON has no comments (use Remove Comments)" });
    }
    let mut p = Parser { list: &t.list, next: 0, len: text.len() };
    let v = p.value(0)?;
    match p.peek() {
        Some(extra) => Err(Error { at: extra.start, what: "more text after the value" }),
        None => Ok(v),
    }
}

/// The name a quoted string stands for.
fn unquoted(quoted: &str) -> String {
    serde_json::from_str(quoted).unwrap_or_else(|_| quoted.trim_matches('"').to_owned())
}

fn write(v: &Value, src: &str, depth: Option<usize>, sort: bool, out: &mut String) {
    let line = |out: &mut String, d: usize| {
        out.push('\n');
        (0..d).for_each(|_| out.push_str(INDENT));
    };
    match v {
        Value::Scalar(a, b) => out.push_str(&src[*a..*b]),
        Value::Array(_, _, items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if let Some(d) = depth {
                    line(out, d + 1);
                }
                write(item, src, depth.map(|d| d + 1), sort, out);
            }
            if let (Some(d), false) = (depth, items.is_empty()) {
                line(out, d);
            }
            out.push(']');
        }
        Value::Object(_, _, items) => {
            let mut order: Vec<&((usize, usize), Value)> = items.iter().collect();
            if sort {
                order.sort_by_cached_key(|((a, b), _)| unquoted(&src[*a..*b]));
            }
            out.push('{');
            for (i, ((a, b), item)) in order.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                if let Some(d) = depth {
                    line(out, d + 1);
                }
                out.push_str(&src[*a..*b]);
                out.push_str(if depth.is_some() { ": " } else { ":" });
                write(item, src, depth.map(|d| d + 1), sort, out);
            }
            if let (Some(d), false) = (depth, items.is_empty()) {
                line(out, d);
            }
            out.push('}');
        }
    }
}

fn render(text: &str, pretty: bool, sort: bool) -> Result<String, Error> {
    let v = parse(text)?;
    let mut out = String::with_capacity(text.len());
    write(&v, text, pretty.then_some(0), sort, &mut out);
    Ok(out)
}

/// One item per line, indented by two spaces.
pub fn format(text: &str) -> Result<String, Error> {
    render(text, true, false)
}

pub fn minify(text: &str) -> Result<String, Error> {
    render(text, false, false)
}

/// Formatted, with the names of every object in order.
pub fn sort_keys(text: &str) -> Result<String, Error> {
    render(text, true, true)
}

/// Take out comments and commas before a closing sign (JSONC to JSON); everything else stays.
pub fn strip_comments(text: &str) -> Result<String, Error> {
    let t = tokens(text)?;
    let mut cut = t.comments.clone();
    for pair in t.list.windows(2) {
        if pair[0].kind == Kind::Punct(b',') && matches!(pair[1].kind, Kind::Punct(b'}' | b']')) {
            cut.push((pair[0].start, pair[0].end));
        }
    }
    cut.sort_unstable();
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for (a, b) in cut {
        out.push_str(&text[from..a]);
        from = b;
    }
    out.push_str(&text[from..]);
    // Lines that held only a comment go; blank lines that were there before stay.
    let kept: Vec<&str> = out.split('\n').zip(text_lines_after_cut(text, &t.comments)).filter(|(l, only_comment)| !(*only_comment && l.trim().is_empty())).map(|(l, _)| l.trim_end()).collect();
    Ok(kept.join("\n"))
}

/// For each line that is left after the cuts: whether a comment was on it.
fn text_lines_after_cut(text: &str, comments: &[(usize, usize)]) -> Vec<bool> {
    let mut flags = vec![false];
    for (i, c) in text.bytes().enumerate() {
        let inside = comments.iter().any(|&(a, b)| (a..b).contains(&i));
        if inside {
            if let Some(f) = flags.last_mut() {
                *f = true;
            }
        } else if c == b'\n' {
            flags.push(false);
        }
    }
    flags
}

/// The text as one JSON string, quotes included.
pub fn escape(text: &str) -> String {
    serde_json::Value::from(text).to_string()
}

/// The content of a JSON string, given with or without its quotes.
pub fn unescape(text: &str) -> Result<String, Error> {
    let t = text.trim().trim_end_matches(',');
    let quoted = if t.len() > 1 && t.starts_with('"') && t.ends_with('"') { t.to_owned() } else { format!("\"{t}\"") };
    serde_json::from_str(&quoted).map_err(|_| Error { at: 0, what: "this is not an escaped string" })
}

/// JSON Lines (one value per line) to a formatted array.
pub fn lines_to_array(text: &str) -> Result<String, Error> {
    let mut items = Vec::new();
    let mut at = 0;
    for line in text.split('\n') {
        if !line.trim().is_empty() {
            items.push(minify(line).map_err(|e| Error { at: at + e.at, ..e })?);
        }
        at += line.len() + 1;
    }
    format(&format!("[{}]", items.join(",")))
}

/// An array to JSON Lines.
pub fn array_to_lines(text: &str) -> Result<String, Error> {
    match parse(text)? {
        Value::Array(_, _, items) => Ok(items
            .iter()
            .map(|v| {
                let mut out = String::new();
                write(v, text, None, false, &mut out);
                out
            })
            .collect::<Vec<_>>()
            .join("\n")),
        v => Err(Error { at: v.span().0, what: "the text is not an array" }),
    }
}

/// The path to the value at byte offset `at`, like `$.items[2].name`.
pub fn path_at(text: &str, at: usize) -> Result<String, Error> {
    let t = tokens(text)?;
    let mut p = Parser { list: &t.list, next: 0, len: text.len() };
    let mut v = &p.value(0)?;
    let mut path = String::from("$");
    loop {
        match v {
            Value::Array(_, _, items) => match items.iter().position(|i| (i.span().0..=i.span().1).contains(&at)) {
                Some(n) => {
                    path.push_str(&format!("[{n}]"));
                    v = &items[n];
                }
                None => return Ok(path),
            },
            Value::Object(_, _, items) => match items.iter().find(|((a, _), i)| (*a..=i.span().1).contains(&at)) {
                Some(((a, b), item)) => {
                    let name = unquoted(&text[*a..*b]);
                    let plain = name.chars().next().is_some_and(|c| c.is_alphabetic() || c == '_') && name.chars().all(|c| c.is_alphanumeric() || c == '_');
                    path.push_str(&if plain { format!(".{name}") } else { format!("[{}]", escape(&name)) });
                    v = item;
                }
                None => return Ok(path),
            },
            Value::Scalar(..) => return Ok(path),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SRC: &str = "{\"b\":[1.50,1e400,12345678901234567890],\"a\":{\"x y\":null,\"é\":\"\\u0041\"},\"e\":{},\"f\":[]}";

    #[test]
    fn format_keeps_order_and_values_and_minify_reverses_it() {
        let f = format(SRC).unwrap();
        assert!(f.starts_with("{\n  \"b\": [\n    1.50,\n    1e400,\n    12345678901234567890\n  ],"), "{f}");
        assert!(f.ends_with("\"e\": {},\n  \"f\": []\n}"), "{f}");
        assert_eq!(minify(&f).unwrap(), SRC);
        assert!(sort_keys(SRC).unwrap().starts_with("{\n  \"a\""));
    }

    #[test]
    fn errors_name_the_place() {
        for (text, line, col, part) in [
            ("{\n  \"a\": 1,\n}", 2, 9, "comma before"),
            ("{a:1}", 1, 2, "not a JSON value"),
            ("[1 2]", 1, 4, "expected"),
            ("[01]", 1, 2, "not a JSON"),
            ("\"abc", 1, 1, "not closed"),
            ("{} x", 1, 4, "not a JSON"),
            ("[] []", 1, 4, "more text"),
            ("// c\n1", 1, 1, "comments"),
            ("", 1, 1, "missing"),
        ] {
            let e = parse(text).unwrap_err();
            assert_eq!(e.line_col(text), (line, col), "{text}: {}", e.what);
            assert!(e.what.contains(part), "{text}: {}", e.what);
        }
        assert!(parse(&"[".repeat(100_000)).is_err());
    }

    #[test]
    fn comments_and_trailing_commas_go() {
        let text = "// head\n{\n  \"u\": \"http://x\", /* why */\n\n  \"a\": [1, 2,],\n}";
        let clean = strip_comments(text).unwrap();
        assert_eq!(clean, "{\n  \"u\": \"http://x\",\n\n  \"a\": [1, 2]\n}");
        parse(&clean).unwrap();
    }

    #[test]
    fn strings_and_lines() {
        assert_eq!(escape("a \"b\"\n\tc"), "\"a \\\"b\\\"\\n\\tc\"");
        assert_eq!(unescape("\"a\\nb\",").unwrap(), "a\nb");
        assert_eq!(unescape("x\\u0041").unwrap(), "xA");
        assert!(unescape("a\nb").is_err());
        let arr = lines_to_array("{\"a\": 1}\n\n[2]\n").unwrap();
        assert_eq!(array_to_lines(&arr).unwrap(), "{\"a\":1}\n[2]");
        assert!(array_to_lines("{}").is_err());
        assert_eq!(lines_to_array("1\n{\n").unwrap_err().line_col("1\n{\n").0, 2);
    }

    #[test]
    fn path_of_a_place() {
        let text = "{\"items\": [ {\"n\": 1}, {\"x y\": [true]} ]}";
        let at = |s: &str| text.find(s).unwrap();
        assert_eq!(path_at(text, at("1}")).unwrap(), "$.items[0].n");
        assert_eq!(path_at(text, at("true")).unwrap(), "$.items[1][\"x y\"][0]");
        assert_eq!(path_at(text, 0).unwrap(), "$");
    }
}
