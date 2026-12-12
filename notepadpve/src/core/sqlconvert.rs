//! Script conversion between T-SQL (SQL Server) and PostgreSQL, for the common constructs.
//! It works on tokens, so text in strings and comments is never touched and the layout stays.
//! What it cannot convert gets a `/* TODO: ... */` comment in front.

use super::sqltools::Dialect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum K {
    Space,
    Comment,
    Str,
    /// `"name"` or `[name]`.
    Quoted,
    Word,
    Number,
    Punct,
}

#[derive(Clone, Debug)]
struct Tok {
    k: K,
    s: String,
}

impl Tok {
    fn is(&self, word: &str) -> bool {
        self.k == K::Word && self.s.eq_ignore_ascii_case(word)
    }
    fn p(&self, punct: &str) -> bool {
        self.k == K::Punct && self.s == punct
    }
    fn sig(&self) -> bool {
        !matches!(self.k, K::Space | K::Comment)
    }
}

fn tokenize(src: &str, d: Dialect) -> Vec<Tok> {
    let c: Vec<char> = src.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    let word = |x: char| x.is_alphanumeric() || matches!(x, '_' | '@' | '#' | '$');
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let start = i;
        let x = c[i];
        let k = if x.is_whitespace() {
            while at(i).is_whitespace() {
                i += 1;
            }
            K::Space
        } else if x == '-' && at(i + 1) == '-' {
            while i < c.len() && c[i] != '\n' && c[i] != '\r' {
                i += 1;
            }
            K::Comment
        } else if x == '/' && at(i + 1) == '*' {
            // Both dialects nest block comments.
            let mut depth = 0;
            while i < c.len() {
                if c[i] == '/' && at(i + 1) == '*' {
                    depth += 1;
                    i += 2;
                } else if c[i] == '*' && at(i + 1) == '/' {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            K::Comment
        } else if x == '\'' || (matches!(x, 'N' | 'n' | 'E' | 'e') && at(i + 1) == '\'') {
            let escapes = matches!(x, 'E' | 'e');
            i += if x == '\'' { 1 } else { 2 };
            while i < c.len() {
                // A doubled quote, or a backslash pair in an escape string, stays inside.
                if (escapes && c[i] == '\\') || (c[i] == '\'' && at(i + 1) == '\'') {
                    i += 2;
                } else if c[i] == '\'' {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            K::Str
        } else if x == '"' || (x == '[' && d == Dialect::TSql) {
            let close = if x == '"' { '"' } else { ']' };
            i += 1;
            while i < c.len() {
                if c[i] == close && at(i + 1) == close {
                    i += 2;
                } else if c[i] == close {
                    i += 1;
                    break;
                } else {
                    i += 1;
                }
            }
            K::Quoted
        } else if x == '$' && d == Dialect::Postgres && (at(i + 1) == '$' || at(i + 1).is_alphabetic()) {
            // Dollar-quoted body: $$ ... $$ or $tag$ ... $tag$.
            let mut j = i + 1;
            while at(j).is_alphanumeric() || at(j) == '_' {
                j += 1;
            }
            if at(j) == '$' {
                let tag: Vec<char> = c[i..=j].to_vec();
                i = j + 1;
                while i < c.len() && !c[i..].starts_with(&tag) {
                    i += 1;
                }
                i += tag.len();
                K::Str
            } else {
                i += 1;
                K::Punct
            }
        } else if x.is_ascii_digit() {
            while at(i).is_ascii_alphanumeric() || at(i) == '.' {
                i += 1;
            }
            K::Number
        } else if word(x) {
            while word(at(i)) {
                i += 1;
            }
            K::Word
        } else {
            let two: String = [x, at(i + 1)].iter().collect();
            i += if ["::", "||", "<=", ">=", "<>", "!=", "+=", "->", "~*", "!~"].contains(&two.as_str()) { 2 } else { 1 };
            K::Punct
        };
        i = i.min(c.len());
        out.push(Tok { k, s: c[start..i].iter().collect() });
    }
    out
}

fn next_sig(t: &[Tok], mut i: usize) -> Option<usize> {
    while i < t.len() {
        if t[i].sig() {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn prev_sig(t: &[Tok], i: usize) -> Option<usize> {
    (0..i).rev().find(|&j| t[j].sig())
}

/// True when the significant tokens from `i` are these words or punctuation marks.
fn seq(t: &[Tok], i: usize, what: &[&str]) -> Option<usize> {
    let mut at = i;
    let mut last = i;
    for w in what {
        let j = next_sig(t, at)?;
        if !(t[j].is(w) || t[j].p(w)) {
            return None;
        }
        last = j;
        at = j + 1;
    }
    Some(last)
}

/// The closing bracket of the one at `open`.
fn close_of(t: &[Tok], open: usize) -> Option<usize> {
    let mut depth = 0;
    for (i, x) in t.iter().enumerate().skip(open) {
        if x.p("(") {
            depth += 1;
        } else if x.p(")") {
            depth -= 1;
            if depth == 0 {
                return Some(i);
            }
        }
    }
    None
}

/// Arguments between the brackets, split at commas of the outer level.
fn split_args(inner: &[Tok]) -> Vec<&[Tok]> {
    let (mut out, mut depth, mut from) = (Vec::new(), 0, 0);
    for (i, x) in inner.iter().enumerate() {
        if x.p("(") {
            depth += 1;
        } else if x.p(")") {
            depth -= 1;
        } else if x.p(",") && depth == 0 {
            out.push(&inner[from..i]);
            from = i + 1;
        }
    }
    out.push(&inner[from..]);
    out
}

fn text(t: &[Tok]) -> String {
    t.iter().map(|x| x.s.as_str()).collect::<String>().trim().to_owned()
}

/// Words that cannot be used as bare names (the common ones).
const RESERVED: &[&str] = &[
    "all", "and", "any", "array", "as", "asc", "between", "both", "case", "cast", "check", "collate", "column", "constraint", "create", "cross", "current_date", "current_time", "current_timestamp", "current_user", "default", "desc", "distinct", "do",
    "else", "end", "except", "false", "fetch", "for", "foreign", "from", "full", "grant", "group", "having", "in", "index", "inner", "intersect", "into", "is", "join", "key", "leading", "left", "like", "limit", "not", "null", "offset", "on", "only", "or",
    "order", "outer", "primary", "references", "returning", "right", "select", "table", "then", "to", "trailing", "true", "union", "unique", "user", "using", "values", "when", "where", "window", "with",
];

fn bare_name(n: &str) -> bool {
    n.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !RESERVED.contains(&n.to_ascii_lowercase().as_str())
}

/// Words that start a new statement when they begin a line.
const STARTERS: &[&str] = &["select", "insert", "update", "delete", "create", "alter", "drop", "declare", "set", "if", "print", "exec", "execute", "truncate", "with", "begin", "go"];

/// True when the word before a type name shows that it is used as a type (not as a column).
fn type_position(t: &[Tok], i: usize) -> bool {
    let Some(p) = prev_sig(t, i) else { return false };
    let x = &t[p];
    x.is("as") || x.k == K::Quoted || (x.k == K::Word && !["select", "from", "where", "and", "or", "by", "on", "set", "not", "into", "update", "join", "when", "then", "else", "distinct", "table", "top", "case", "in", "like"].iter().any(|w| x.is(w)))
}

struct Run {
    out: String,
    todo: usize,
}

impl Run {
    fn todo(&mut self, what: &str) {
        self.todo += 1;
        self.out.push_str(&format!("/* TODO: {what} */ "));
    }
}

/// Convert a T-SQL or PostgreSQL script into the other one. Returns the script and the number of
/// places marked for manual work.
pub fn convert(src: &str, from: Dialect, to: Dialect) -> Result<(String, usize), String> {
    let mut run = Run { out: String::new(), todo: 0 };
    let tokens = tokenize(src, from);
    match (from, to) {
        (Dialect::TSql, Dialect::Postgres) => to_postgres(&tokens, &mut run),
        (Dialect::Postgres, Dialect::TSql) => to_tsql(&tokens, &mut run),
        _ => return Err("Conversion works between T-SQL and PostgreSQL only".into()),
    }
    // Keep the line breaks of the source.
    let out = if src.contains("\r\n") { run.out.replace("\r\n", "\n").replace('\n', "\r\n") } else { run.out };
    Ok((out, run.todo))
}

/// Convert a part of the script (a function argument) on its own.
fn part(t: &[Tok], run: &mut Run, f: fn(&[Tok], &mut Run)) -> String {
    let mut sub = Run { out: String::new(), todo: 0 };
    f(t, &mut sub);
    run.todo += sub.todo;
    sub.out.trim().to_owned()
}

fn pg_name(quoted: &str) -> String {
    let open = quoted.starts_with('[');
    let inner = &quoted[1..quoted.len().saturating_sub(1).max(1)];
    let name = if open { inner.replace("]]", "]") } else { inner.replace("\"\"", "\"") };
    // A plain name stays bare, so it matches the unquoted uses of the same name.
    if bare_name(&name) { name } else { format!("\"{}\"", name.replace('"', "\"\"")) }
}

fn pg_type(t: &[Tok], i: usize) -> Option<(String, usize)> {
    let w = t[i].s.to_ascii_lowercase();
    let args = next_sig(t, i + 1).filter(|&j| t[j].p("(")).and_then(|j| close_of(t, j).map(|e| (text(&t[j + 1..e]), e)));
    let max = args.as_ref().is_some_and(|(a, _)| a.eq_ignore_ascii_case("max"));
    let keep = |name: &str| (name.to_owned(), i);
    let all = |name: &str| (name.to_owned(), args.as_ref().map_or(i, |&(_, e)| e));
    Some(match w.as_str() {
        "nvarchar" | "varchar" if max => all("TEXT"),
        "varbinary" | "binary" => all("BYTEA"),
        "nvarchar" => keep("VARCHAR"),
        "nchar" => keep("CHAR"),
        "ntext" => keep("TEXT"),
        "image" => keep("BYTEA"),
        "datetime" | "smalldatetime" => keep("TIMESTAMP"),
        "datetime2" => match &args {
            Some((a, e)) => (format!("TIMESTAMP({})", a.parse::<u8>().unwrap_or(6).min(6)), *e),
            None => keep("TIMESTAMP"),
        },
        "datetimeoffset" => all("TIMESTAMPTZ"),
        "bit" => keep("BOOLEAN"),
        "tinyint" => keep("SMALLINT"),
        "uniqueidentifier" => keep("UUID"),
        "money" => keep("NUMERIC(19,4)"),
        "smallmoney" => keep("NUMERIC(10,4)"),
        "float" if args.is_none() => keep("DOUBLE PRECISION"),
        _ => return None,
    })
}

/// Rewrites of T-SQL function calls. `None` leaves the call as it is.
fn pg_call(name: &str, args: &[&[Tok]], run: &mut Run) -> Option<String> {
    let a: Vec<String> = args.iter().map(|x| part(x, run, to_postgres)).collect();
    let n = a.len();
    let unit = |u: &str| match u.to_ascii_lowercase().as_str() {
        "year" | "yy" | "yyyy" => Some("year"),
        "quarter" | "qq" | "q" => Some("quarter"),
        "month" | "mm" | "m" => Some("month"),
        "week" | "wk" | "ww" => Some("week"),
        "day" | "dd" | "d" => Some("day"),
        "hour" | "hh" => Some("hour"),
        "minute" | "mi" | "n" => Some("minute"),
        "second" | "ss" | "s" => Some("second"),
        _ => None,
    };
    Some(match (name, n) {
        ("isnull", 2) => format!("COALESCE({}, {})", a[0], a[1]),
        ("len", 1) => format!("LENGTH({})", a[0]),
        ("datalength", 1) => format!("OCTET_LENGTH({})", a[0]),
        ("getdate" | "sysdatetime", _) => "CURRENT_TIMESTAMP".into(),
        ("getutcdate" | "sysutcdatetime", _) => "(CURRENT_TIMESTAMP AT TIME ZONE 'UTC')".into(),
        ("newid", _) => "gen_random_uuid()".into(),
        ("scope_identity", _) => "lastval()".into(),
        ("charindex", 2) => format!("STRPOS({}, {})", a[1], a[0]),
        ("iif", 3) => format!("CASE WHEN {} THEN {} ELSE {} END", a[0], a[1], a[2]),
        ("convert", 2) => {
            let toks = tokenize(&a[0], Dialect::TSql);
            let ty = toks.first().and_then(|_| pg_type(&toks, 0)).map_or_else(|| a[0].clone(), |(ty, end)| format!("{ty}{}", text(&toks[end + 1..])));
            format!("CAST({} AS {ty})", a[1])
        }
        ("year" | "month" | "day", 1) => format!("EXTRACT({} FROM {})", name.to_ascii_uppercase(), a[0]),
        ("datepart", 2) => format!("EXTRACT({} FROM {})", unit(&a[0])?.to_ascii_uppercase(), a[1]),
        ("dateadd", 3) => {
            let (u, step) = match unit(&a[0])? {
                "quarter" => ("month", format!("({}) * 3", a[1])),
                u => (u, if a[1].chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { a[1].clone() } else { format!("({})", a[1]) }),
            };
            format!("({} + {step} * INTERVAL '1 {u}')", a[2])
        }
        _ => return None,
    })
}

fn to_postgres(t: &[Tok], run: &mut Run) {
    // TOP n becomes LIMIT n at the end of its SELECT: (bracket depth, count).
    let mut limits: Vec<(usize, String)> = Vec::new();
    let mut depth = 0usize;
    // Byte length of the output up to the last significant token.
    let mut end = run.out.len();
    let flush = |limits: &mut Vec<(usize, String)>, depth: usize, run: &mut Run, end: &mut usize| {
        while limits.last().is_some_and(|l| l.0 >= depth) {
            let (_, n) = limits.pop().unwrap_or_default();
            let add = format!(" LIMIT {n}");
            run.out.insert_str(*end, &add);
            *end += add.len();
        }
    };
    let mut i = 0;
    while i < t.len() {
        let x = &t[i];
        if !x.sig() {
            run.out.push_str(&x.s);
            i += 1;
            continue;
        }
        let lower = x.s.to_ascii_lowercase();
        let line_start = t[..i].iter().rev().take_while(|p| !p.sig()).any(|p| p.s.contains('\n'));
        let set_op = prev_sig(t, i).is_some_and(|p| ["union", "all", "intersect", "except"].iter().any(|w| t[p].is(w)));
        if x.p(";") {
            flush(&mut limits, depth, run, &mut end);
        } else if x.p(")") {
            flush(&mut limits, depth, run, &mut end);
            depth = depth.saturating_sub(1);
        } else if x.p("(") {
            depth += 1;
        } else if line_start && !set_op && x.k == K::Word && STARTERS.contains(&lower.as_str()) && !(lower == "with" && seq(t, i + 1, &["("]).is_some()) {
            flush(&mut limits, depth, run, &mut end);
        }

        // GO separates batches: a semicolon does that here.
        if x.is("go") && line_start_or_first(t, i) {
            let ended = run.out[..end].ends_with(';') || run.out[..end].trim().is_empty();
            if !ended {
                run.out.insert(end, ';');
                end += 1;
            }
            run.out.truncate(run.out.trim_end_matches([' ', '\t']).len());
            i += 1;
            continue;
        }
        // Table hints and session settings have no counterpart.
        if let Some(e) = seq(t, i, &["with", "(", "nolock", ")"]).or_else(|| seq(t, i, &["(", "nolock", ")"])) {
            if x.p("(") {
                depth = depth.saturating_sub(1);
            }
            run.out.truncate(run.out.trim_end_matches([' ', '\t']).len());
            i = e + 1;
            continue;
        }
        if x.is("set") {
            if let Some(j) = next_sig(t, i + 1).filter(|&j| ["nocount", "ansi_nulls", "quoted_identifier", "ansi_padding", "xact_abort"].iter().any(|w| t[j].is(w))) {
                if let Some(v) = next_sig(t, j + 1) {
                    run.out.push_str(&format!("-- SET {} {} has no counterpart", t[j].s, t[v].s));
                    let semi = next_sig(t, v + 1).filter(|&s| t[s].p(";"));
                    i = semi.unwrap_or(v) + 1;
                    continue;
                }
            }
        }
        // SELECT [DISTINCT] TOP n
        if x.is("top") && prev_sig(t, i).is_some_and(|p| t[p].is("select") || t[p].is("distinct") || t[p].is("all")) {
            let j = next_sig(t, i + 1);
            let (n, last) = match j {
                Some(j) if t[j].p("(") => close_of(t, j).map_or((None, i), |e| (Some(text(&t[j + 1..e])), e)),
                Some(j) => (Some(t[j].s.clone()), j),
                None => (None, i),
            };
            let extra = next_sig(t, last + 1).is_some_and(|k| t[k].is("percent") || t[k].is("with"));
            match n {
                Some(n) if !extra => {
                    limits.push((depth, n));
                    i = next_sig(t, last + 1).unwrap_or(t.len());
                    continue;
                }
                _ => run.todo("TOP PERCENT / WITH TIES"),
            }
        } else if x.is("top") && prev_sig(t, i).is_some_and(|p| t[p].is("update") || t[p].is("delete") || t[p].is("insert")) {
            run.todo("TOP in a change statement");
        }

        let is_call = x.k == K::Word && next_sig(t, i + 1).is_some_and(|j| t[j].p("("));
        match x.k {
            K::Str if x.s.starts_with(['N', 'n']) => run.out.push_str(&x.s[1..]),
            K::Quoted => run.out.push_str(&pg_name(&x.s)),
            K::Word if x.s.starts_with('#') => {
                let name = x.s.trim_start_matches('#');
                let p = prev_sig(t, i);
                if p.is_some_and(|p| t[p].is("table")) && p.and_then(|p| prev_sig(t, p)).is_some_and(|q| t[q].is("create")) {
                    let at = run.out.to_ascii_uppercase().rfind("TABLE").unwrap_or(run.out.len());
                    run.out.insert_str(at, "TEMP ");
                } else if p.is_some_and(|p| t[p].is("into")) && seq(t, i + 1, &["("]).is_none() {
                    run.out.push_str("TEMP ");
                }
                run.out.push_str(name);
            }
            K::Word if x.s.eq_ignore_ascii_case("dbo") && next_sig(t, i + 1).is_some_and(|j| t[j].p(".")) => {
                i = next_sig(t, i + 1).unwrap_or(i) + 1;
                continue;
            }
            K::Word if x.s.eq_ignore_ascii_case("identity") && prev_sig(t, i).is_some() => {
                run.out.push_str("GENERATED BY DEFAULT AS IDENTITY");
                if let Some(e) = next_sig(t, i + 1).filter(|&j| t[j].p("(")).and_then(|j| close_of(t, j)) {
                    if text(&t[i + 1..=e]).replace(' ', "") != "(1,1)" {
                        run.out.push_str(&format!(" /* TODO: identity seed {} */", text(&t[i + 1..=e])));
                        run.todo += 1;
                    }
                    i = e;
                }
            }
            K::Word if x.s.eq_ignore_ascii_case("@@identity") => run.out.push_str("lastval()"),
            K::Word if is_call => {
                let open = next_sig(t, i + 1).unwrap_or(i);
                let done = close_of(t, open).and_then(|e| {
                    let args = if next_sig(&t[..e], open + 1).is_none() { Vec::new() } else { split_args(&t[open + 1..e]) };
                    let before = run.todo;
                    let r = pg_call(&lower, &args, run);
                    if r.is_none() {
                        run.todo = before; // the arguments are converted again by the main loop
                    }
                    r.map(|r| (r, e))
                });
                match done {
                    Some((r, e)) => {
                        run.out.push_str(&r);
                        i = e;
                    }
                    None => {
                        if ["datediff", "format", "stuff", "patindex", "string_split", "convert", "dateadd", "datepart", "charindex", "try_convert", "try_cast", "eomonth", "isnumeric", "isdate", "object_id"].contains(&lower.as_str()) {
                            run.todo(&format!("function {}", x.s.to_ascii_uppercase()));
                        }
                        match pg_type(t, i).filter(|_| type_position(t, i)) {
                            Some((ty, e)) => {
                                run.out.push_str(&ty);
                                i = e;
                            }
                            None => run.out.push_str(&x.s),
                        }
                    }
                }
            }
            K::Word => {
                if let Some((ty, e)) = pg_type(t, i).filter(|_| type_position(t, i)) {
                    run.out.push_str(&ty);
                    i = e;
                } else {
                    let what = if x.s.starts_with("@@") {
                        Some("server variable")
                    } else if x.is("declare") || x.is("exec") || x.is("execute") || x.is("merge") || x.is("pivot") || x.is("unpivot") || x.is("raiserror") || x.is("throw") || x.is("while") || x.is("cursor") {
                        Some("T-SQL statement")
                    } else if x.is("apply") && prev_sig(t, i).is_some_and(|p| t[p].is("cross") || t[p].is("outer")) {
                        Some("APPLY, use JOIN LATERAL")
                    } else if (x.is("procedure") || x.is("proc") || x.is("function") || x.is("trigger")) && prev_sig(t, i).is_some_and(|p| t[p].is("create") || t[p].is("alter")) {
                        Some("procedure, function or trigger body")
                    } else if x.s.starts_with('@') && !run.out.contains("TODO: variable") {
                        Some("variable")
                    } else {
                        None
                    };
                    if let Some(w) = what {
                        run.todo(w);
                    }
                    run.out.push_str(&x.s);
                }
            }
            K::Punct if x.s == "+" => {
                // Next to a string literal a plus joins text.
                let is_str = |j: Option<usize>| j.is_some_and(|j| t[j].k == K::Str);
                run.out.push_str(if is_str(prev_sig(t, i)) || is_str(next_sig(t, i + 1)) { "||" } else { "+" });
            }
            _ => run.out.push_str(&x.s),
        }
        end = run.out.len();
        i += 1;
    }
    flush(&mut limits, 0, run, &mut end);
}

fn line_start_or_first(t: &[Tok], i: usize) -> bool {
    prev_sig(t, i).is_none() || t[..i].iter().rev().take_while(|p| !p.sig()).any(|p| p.s.contains('\n'))
}

fn ts_type(t: &[Tok], i: usize) -> Option<(String, usize)> {
    let w = t[i].s.to_ascii_lowercase();
    let keep = |name: &str| (name.to_owned(), i);
    Some(match w.as_str() {
        "text" | "json" | "jsonb" => keep("NVARCHAR(MAX)"),
        "varchar" => keep("NVARCHAR"),
        "boolean" | "bool" => keep("BIT"),
        "timestamptz" => keep("DATETIMEOFFSET"),
        "timestamp" => match seq(t, i + 1, &["with", "time", "zone"]) {
            Some(e) => ("DATETIMEOFFSET".into(), e),
            None => ("DATETIME2".into(), seq(t, i + 1, &["without", "time", "zone"]).unwrap_or(i)),
        },
        "serial" => keep("INT IDENTITY(1,1)"),
        "bigserial" => keep("BIGINT IDENTITY(1,1)"),
        "smallserial" => keep("SMALLINT IDENTITY(1,1)"),
        "uuid" => keep("UNIQUEIDENTIFIER"),
        "bytea" => keep("VARBINARY(MAX)"),
        "double" => ("FLOAT".into(), seq(t, i + 1, &["precision"])?),
        _ => return None,
    })
}

fn ts_call(name: &str, args: &[&[Tok]], run: &mut Run) -> Option<String> {
    let a: Vec<String> = args.iter().map(|x| part(x, run, to_tsql)).collect();
    Some(match (name, a.len()) {
        ("length", 1) => format!("LEN({})", a[0]),
        ("octet_length", 1) => format!("DATALENGTH({})", a[0]),
        ("now", 0) => "SYSDATETIME()".into(),
        ("gen_random_uuid", 0) => "NEWID()".into(),
        ("lastval", 0) => "SCOPE_IDENTITY()".into(),
        ("strpos", 2) => format!("CHARINDEX({}, {})", a[1], a[0]),
        ("extract", 1) => {
            let toks = tokenize(&a[0], Dialect::Postgres);
            let unit = next_sig(&toks, 0)?;
            let from = next_sig(&toks, unit + 1).filter(|&j| toks[j].is("from"))?;
            format!("DATEPART({}, {})", toks[unit].s.to_ascii_lowercase(), text(&toks[from + 1..]))
        }
        _ => return None,
    })
}

/// Byte position in `out` where the value before a `::` cast begins.
fn operand_start(out: &str) -> usize {
    let toks = tokenize(out, Dialect::TSql);
    let Some(mut i) = prev_sig(&toks, toks.len()) else { return out.len() };
    if toks[i].p(")") {
        let mut depth = 0;
        loop {
            depth += if toks[i].p(")") { 1 } else if toks[i].p("(") { -1 } else { 0 };
            if depth == 0 || i == 0 {
                break;
            }
            i -= 1;
        }
        // The function name in front belongs to it.
        if i > 0 && toks[i - 1].k == K::Word && !RESERVED.contains(&toks[i - 1].s.to_ascii_lowercase().as_str()) {
            i -= 1;
        }
    }
    while i >= 2 && toks[i - 1].p(".") {
        i -= 2;
    }
    toks[..i].iter().map(|t| t.s.len()).sum()
}

fn to_tsql(t: &[Tok], run: &mut Run) {
    // Output position after the SELECT [DISTINCT] of each bracket depth, and whether it has ORDER BY.
    let mut selects: Vec<(usize, usize, bool)> = Vec::new();
    let mut depth = 0usize;
    let mut i = 0;
    while i < t.len() {
        let x = &t[i];
        if !x.sig() {
            run.out.push_str(&x.s);
            i += 1;
            continue;
        }
        let lower = x.s.to_ascii_lowercase();
        if x.p("(") {
            depth += 1;
        } else if x.p(")") {
            selects.retain(|s| s.0 < depth);
            depth = depth.saturating_sub(1);
        } else if x.p(";") {
            selects.clear();
        } else if x.is("order") {
            if let Some(s) = selects.iter_mut().rev().find(|s| s.0 == depth) {
                s.2 = true;
            }
        }

        // LIMIT and OFFSET
        if x.is("limit") || x.is("offset") {
            let value = |j: usize| next_sig(t, j + 1).filter(|&v| t[v].k == K::Number || t[v].s.starts_with(['$', ':', '@']));
            if let Some(v) = value(i) {
                let other = next_sig(t, v + 1).filter(|&o| (t[o].is("limit") || t[o].is("offset")) && !t[o].is(&x.s));
                let second = other.and_then(value);
                let (limit, offset, last) = match (x.is("limit"), second) {
                    (true, Some(o)) => (Some(&t[v].s), Some(&t[o].s), o),
                    (true, None) => (Some(&t[v].s), None, v),
                    (false, Some(l)) => (Some(&t[l].s), Some(&t[v].s), l),
                    (false, None) => (None, Some(&t[v].s), v),
                };
                let select = selects.iter().rev().find(|s| s.0 == depth).copied();
                match (limit, offset, select) {
                    (Some(n), None, Some((_, pos, _))) => {
                        run.out.truncate(run.out.trim_end().len());
                        run.out.insert_str(pos, &format!(" TOP ({n})"));
                    }
                    (limit, Some(o), select) => {
                        if !select.is_some_and(|s| s.2) {
                            run.out.push_str("ORDER BY (SELECT NULL) ");
                        }
                        run.out.push_str(&format!("OFFSET {o} ROWS"));
                        if let Some(n) = limit {
                            run.out.push_str(&format!(" FETCH NEXT {n} ROWS ONLY"));
                        }
                    }
                    (Some(_), None, None) => {
                        run.todo("LIMIT without SELECT");
                        run.out.push_str(&text(&t[i..=v]));
                    }
                    (None, None, _) => {}
                }
                i = last + 1;
                continue;
            }
        }
        // value::type
        if x.p("::") {
            if let Some(ty) = next_sig(t, i + 1) {
                let (name, mut e) = ts_type(t, ty).unwrap_or_else(|| (t[ty].s.clone(), ty));
                let mut name = name;
                if let Some(close) = next_sig(t, e + 1).filter(|&j| t[j].p("(")).and_then(|j| close_of(t, j)) {
                    name.push_str(&text(&t[e + 1..=close]));
                    e = close;
                }
                let at = operand_start(&run.out);
                let value = run.out.split_off(at);
                run.out.push_str(&format!("CAST({} AS {name})", value.trim_end()));
                i = e + 1;
                if next_sig(t, i).is_some_and(|j| t[j].p("[")) {
                    run.todo("array type");
                }
                continue;
            }
        }

        let is_call = x.k == K::Word && next_sig(t, i + 1).is_some_and(|j| t[j].p("("));
        match x.k {
            K::Str if x.s.starts_with('$') => {
                run.todo("dollar-quoted body");
                run.out.push_str(&x.s);
            }
            K::Str if x.s.starts_with(['E', 'e']) => {
                run.todo("escape string");
                run.out.push_str(&x.s);
            }
            K::Str if !x.s.is_ascii() && x.s.starts_with('\'') => {
                run.out.push('N');
                run.out.push_str(&x.s);
            }
            K::Quoted => {
                let name = x.s[1..x.s.len().saturating_sub(1).max(1)].replace("\"\"", "\"");
                run.out.push_str(&format!("[{}]", name.replace(']', "]]")));
            }
            K::Word if x.is("true") => run.out.push('1'),
            K::Word if x.is("false") => run.out.push('0'),
            K::Word if x.is("ilike") => run.out.push_str("LIKE"),
            K::Word if x.is("current_date") => run.out.push_str("CAST(GETDATE() AS DATE)"),
            K::Word if x.is("generated") => match seq(t, i + 1, &["by", "default", "as", "identity"]).or_else(|| seq(t, i + 1, &["always", "as", "identity"])) {
                Some(e) => {
                    run.out.push_str("IDENTITY(1,1)");
                    i = e;
                }
                None => {
                    run.todo("generated column");
                    run.out.push_str(&x.s);
                }
            },
            K::Word if is_call => {
                let open = next_sig(t, i + 1).unwrap_or(i);
                let done = close_of(t, open).and_then(|e| {
                    let args = if next_sig(&t[..e], open + 1).is_none() { Vec::new() } else { split_args(&t[open + 1..e]) };
                    let before = run.todo;
                    let r = ts_call(&lower, &args, run);
                    if r.is_none() {
                        run.todo = before;
                    }
                    r.map(|r| (r, e))
                });
                match done {
                    Some((r, e)) => {
                        run.out.push_str(&r);
                        i = e;
                    }
                    None => {
                        if ["to_char", "to_date", "to_timestamp", "string_agg", "array_agg", "generate_series", "regexp_replace", "date_trunc", "age", "unnest", "json_build_object", "split_part"].contains(&lower.as_str()) {
                            run.todo(&format!("function {lower}"));
                        }
                        match ts_type(t, i).filter(|_| type_position(t, i)) {
                            Some((ty, e)) => {
                                run.out.push_str(&ty);
                                i = e;
                            }
                            None => run.out.push_str(&x.s),
                        }
                    }
                }
            }
            K::Word => {
                if let Some((ty, e)) = ts_type(t, i).filter(|_| type_position(t, i)) {
                    run.out.push_str(&ty);
                    i = e;
                } else {
                    let what = if x.is("returning") {
                        Some("RETURNING, use OUTPUT")
                    } else if x.is("conflict") && prev_sig(t, i).is_some_and(|p| t[p].is("on")) {
                        Some("ON CONFLICT, use MERGE")
                    } else if x.is("interval") {
                        Some("interval, use DATEADD")
                    } else if (x.is("function") || x.is("procedure") || x.is("trigger")) && prev_sig(t, i).is_some_and(|p| t[p].is("create") || t[p].is("replace")) {
                        Some("procedure, function or trigger body")
                    } else if (x.is("temp") || x.is("temporary")) && seq(t, i + 1, &["table"]).is_some() {
                        Some("temporary table, use #name")
                    } else if x.is("exists") && prev_sig(t, i).is_some_and(|p| t[p].is("not")) && seq(t, i + 1, &["("]).is_none() {
                        Some("IF NOT EXISTS")
                    } else {
                        None
                    };
                    if let Some(w) = what {
                        run.todo(w);
                    }
                    run.out.push_str(&x.s);
                    if x.is("select") {
                        let mut pos = run.out.len();
                        if let Some(d) = next_sig(t, i + 1).filter(|&d| t[d].is("distinct")) {
                            t[i + 1..=d].iter().for_each(|s| run.out.push_str(&s.s));
                            pos = run.out.len();
                            i = d;
                        }
                        selects.retain(|s| s.0 != depth);
                        selects.push((depth, pos, false));
                    }
                }
            }
            K::Punct if x.s == "||" => run.out.push('+'),
            K::Punct if matches!(x.s.as_str(), "~" | "~*" | "!~" | "->") => {
                run.todo("operator without counterpart");
                run.out.push_str(&x.s);
            }
            _ => run.out.push_str(&x.s),
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pg(s: &str) -> String {
        convert(s, Dialect::TSql, Dialect::Postgres).unwrap().0
    }
    fn ts(s: &str) -> String {
        convert(s, Dialect::Postgres, Dialect::TSql).unwrap().0
    }

    #[test]
    fn top_becomes_limit_at_the_end_of_its_select() {
        assert_eq!(pg("SELECT TOP 10 a FROM t ORDER BY a;"), "SELECT a FROM t ORDER BY a LIMIT 10;");
        assert_eq!(pg("SELECT DISTINCT TOP (5) a FROM t"), "SELECT DISTINCT a FROM t LIMIT 5");
        assert_eq!(pg("SELECT x, (SELECT TOP 1 y FROM u) FROM t"), "SELECT x, (SELECT y FROM u LIMIT 1) FROM t");
        assert_eq!(pg("SELECT TOP 1 a FROM t -- first\nSELECT b FROM u"), "SELECT a FROM t LIMIT 1 -- first\nSELECT b FROM u");
        assert_eq!(pg("SELECT TOP 2 a FROM t\r\nGO\r\n"), "SELECT a FROM t LIMIT 2;\r\n\r\n");
        assert!(pg("SELECT TOP 5 PERCENT a FROM t").contains("TODO: TOP PERCENT"));
    }

    #[test]
    fn names_strings_and_functions_to_postgres() {
        assert_eq!(pg("SELECT [Name], [Order Id], [user] FROM dbo.[T] WITH (NOLOCK)"), "SELECT Name, \"Order Id\", \"user\" FROM T");
        assert_eq!(pg("SELECT ISNULL(a, N'x'), LEN(b), GETDATE()"), "SELECT COALESCE(a, 'x'), LENGTH(b), CURRENT_TIMESTAMP");
        assert_eq!(pg("SELECT first + ' ' + last, 1 + 2"), "SELECT first || ' ' || last, 1 + 2");
        assert_eq!(pg("SELECT IIF(LEN(a) > 1, CHARINDEX('x', a), 0)"), "SELECT CASE WHEN LENGTH(a) > 1 THEN STRPOS(a, 'x') ELSE 0 END");
        assert_eq!(pg("SELECT CONVERT(NVARCHAR(10), id), DATEADD(day, -7, d), YEAR(d)"), "SELECT CAST(id AS VARCHAR(10)), (d + (-7) * INTERVAL '1 day'), EXTRACT(YEAR FROM d)");
        // Strings and comments are never touched.
        assert_eq!(pg("SELECT 'TOP [x] GETDATE()' -- ISNULL(a,b)"), "SELECT 'TOP [x] GETDATE()' -- ISNULL(a,b)");
    }

    #[test]
    fn tables_and_types_to_postgres() {
        assert_eq!(
            pg("CREATE TABLE #tmp (id INT IDENTITY(1,1), n NVARCHAR(MAX), d DATETIME2(7), b BIT, g UNIQUEIDENTIFIER, image VARBINARY(MAX))"),
            "CREATE TEMP TABLE tmp (id INT GENERATED BY DEFAULT AS IDENTITY, n TEXT, d TIMESTAMP(6), b BOOLEAN, g UUID, image BYTEA)"
        );
        assert_eq!(pg("SELECT money, image FROM t"), "SELECT money, image FROM t");
        assert!(pg("SET NOCOUNT ON;\nSELECT 1").starts_with("-- SET NOCOUNT ON has no counterpart\n"));
        let (out, n) = convert("DECLARE @a INT\nEXEC p @a", Dialect::TSql, Dialect::Postgres).unwrap();
        assert!(n >= 2 && out.contains("TODO"), "{out}");
    }

    #[test]
    fn postgres_to_tsql() {
        assert_eq!(ts("SELECT a FROM t ORDER BY a LIMIT 10;"), "SELECT TOP (10) a FROM t ORDER BY a;");
        assert_eq!(ts("SELECT a FROM t ORDER BY a LIMIT 10 OFFSET 20"), "SELECT a FROM t ORDER BY a OFFSET 20 ROWS FETCH NEXT 10 ROWS ONLY");
        assert_eq!(ts("SELECT a FROM t OFFSET 5"), "SELECT a FROM t ORDER BY (SELECT NULL) OFFSET 5 ROWS");
        assert_eq!(ts("SELECT \"Order Id\", a || 'é', true FROM t"), "SELECT [Order Id], a + N'é', 1 FROM t");
        assert_eq!(ts("SELECT t.id::text, count(*)::int, length(x), now()"), "SELECT CAST(t.id AS NVARCHAR(MAX)), CAST(count(*) AS int), LEN(x), SYSDATETIME()");
        assert_eq!(ts("CREATE TABLE t (id SERIAL, ok BOOLEAN, at TIMESTAMP WITH TIME ZONE, v VARCHAR(5), d DOUBLE PRECISION)"), "CREATE TABLE t (id INT IDENTITY(1,1), ok BIT, at DATETIMEOFFSET, v NVARCHAR(5), d FLOAT)");
        assert!(ts("INSERT INTO t VALUES (1) RETURNING id").contains("TODO: RETURNING"));
    }

    #[test]
    fn other_pairs_are_refused_and_odd_input_does_not_panic() {
        assert!(convert("x", Dialect::Oracle, Dialect::Postgres).is_err());
        for s in ["'open", "/* open", "[open", "\"", "((( ISNULL(", "SELECT TOP", "LIMIT", "::int", "a::", "$$ x", "IIF()", "GO"] {
            let _ = convert(s, Dialect::TSql, Dialect::Postgres);
            let _ = convert(s, Dialect::Postgres, Dialect::TSql);
        }
    }
}
