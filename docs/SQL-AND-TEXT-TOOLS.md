# File-type tools: SQL and text clean-up (planned)

Status: **requested, not built**. Requests R-15 to R-17 in [SPECIFICATION.md](SPECIFICATION.md) section 12.
Points marked `?n` have an open question (see the end); the text shows the proposed answer.

## 1. Menu and action bar by file type

A tab's language decides which tool menu and action bar are shown: Markdown (today), SQL (new), later others.
Other languages show neither. Changing the language of a tab switches both. Every command is also in the command
palette and the shortcut overview.

## 2. SQL files

- File types: `.sql` `?7`.
- Dialects: T-SQL (Microsoft SQL Server), PostgreSQL, Oracle, MySQL, ANSI SQL. Chosen per tab in the status bar,
  default T-SQL `?6`.
- Tools work on the selection, or on the whole file without a selection. Each run is one undo step.
- Apostrophes inside a value are doubled (`O'Brien` becomes `'O''Brien'`).

### 2.1 Lists and values

Quoted list, one value per line, no comma after the last one:

```text
Abc        'Abc',
Efg   ->   'Efg',
Xyz        'Xyz'
```

Number list `?3`:

```text
1          1,
2     ->   2,
3          3
```

Values that contain a comma `?1` (as requested):

```text
Abc,cde    ->   'Abc\,cde',
Xyz,g4d         'Xyz\,g4d'
```

Insert rows, each delimiter starts a new column `?2`:

```text
Abc,cde    ->   ('Abc','cde'),
Xyz,g4d         ('Xyz','g4d')
```

`WHERE ... IN` `?4`:

```sql
WHERE customer_code IN (
'Abc',
'Efg',
'Xyz'
)
```

### 2.2 Convert to another dialect `?5`

Converts common constructs: row limit (`TOP`, `LIMIT`, `FETCH FIRST`), identifier quoting, string joining,
date and null functions, data types, auto-number columns. The result opens in a new tab; what could not be
converted is marked with a comment. Stored procedures are not part of the first version.

## 3. Text clean-up (all file types)

| Tool | Does |
| --- | --- |
| Trim lines `?8` | Removes leading and trailing white space, visible or invisible, from each selected line, or all lines. |
| Normalise spaces `?9` | Every kind of space (non-breaking, thin, em, ideographic, ...) becomes a normal space; zero-width characters are removed. |
| Normalise apostrophes `?10` | Every kind of single quote or apostrophe becomes `'`; double quotes become `"`. |
| Normalise dashes `?11` | Every kind of dash or minus becomes `-`; every kind of underscore becomes `_`. A dash never becomes an underscore. |

## 4. Task list

### Menu and bar
- [ ] APP-a Tool menu and action bar chosen by the tab's language
- [ ] APP-b Dialect choice in the status bar, remembered

### SQL, requested
- [ ] SQL-1 Quoted list
- [ ] SQL-2 Number list
- [ ] SQL-3 Values with commas
- [ ] SQL-4 Insert rows `('a','b'),`
- [ ] SQL-5 `WHERE ... IN` from a list
- [ ] SQL-6 Convert to dialect

### SQL, suggested additions
- [ ] SQL-7 List back to plain lines (remove quotes, commas, brackets)
- [ ] SQL-8 Same list on one line: `'a', 'b', 'c'`
- [ ] SQL-9 Full `INSERT INTO table (columns)` from rows with a header line, split at 1000 rows for T-SQL
- [ ] SQL-10 `UPDATE` statements from rows with a key column
- [ ] SQL-11 `IN` lists split at 1000 values for Oracle
- [ ] SQL-12 Rows as `SELECT ... UNION ALL` (with `FROM dual` for Oracle)
- [ ] SQL-13 Quote and unquote identifiers: `[a]`, `"a"`, `` `a` ``
- [ ] SQL-14 Keywords to upper or lower case
- [ ] SQL-15 Format (indent) a statement
- [ ] SQL-16 Remove comments
- [ ] SQL-17 Script to program string and back (quotes, joins, line ends)

### Text clean-up, requested
- [ ] TXT-1 Trim lines
- [ ] TXT-2 Normalise spaces
- [ ] TXT-3 Normalise apostrophes and quotes
- [ ] TXT-4 Normalise dashes and underscores

### Text clean-up, suggested additions
- [ ] TXT-5 Remove invisible and control characters (byte order marks inside the text, direction marks)
- [ ] TXT-6 Typographic characters to plain: ellipsis, ligatures, full-width letters
- [ ] TXT-7 Split lines at a delimiter; join lines with a delimiter
- [ ] TXT-8 Keep or delete lines that contain a text
- [ ] TXT-9 Count how often each line occurs
- [ ] TXT-10 Report of unusual characters with their positions

### Other file types, suggested
- [ ] JSON: format, minify, check
- [ ] XML: format, minify, check
- [ ] CSV: align columns, change delimiter, to insert rows, to Markdown table

## 5. Open questions

1. `'Abc\,cde'`: a comma inside quotes needs no escape in any of the five dialects. What reads the result
   (`LIKE`, a split function, an import)? Proposal: plain `'Abc,cde'`, the backslash as an option.
2. `Abc,cde` is one value in one example and two columns in another. Proposal: the command decides. Delimiter:
   tab if present, else semicolon, else comma.
3. When stay values unquoted? What about `007`, `1.5`, `NULL`, empty lines, dates? Proposal: unquoted only if all
   values are plain numbers without a leading zero; `NULL` stays `NULL`; empty lines are skipped.
4. `WHERE ... IN`: ask for the column name? `NOT IN` too? Proposal: ask, empty name gives only the brackets.
5. Conversion: which source and target pairs matter first, and which constructs do your scripts use most?
6. Default dialect, and should it be guessed from the text? Are MariaDB or SQLite needed?
7. Other endings besides `.sql` (`.ddl`, `.tsql`, `.pgsql`, `.pks`, `.pkb`)?
8. Trim removes indentation too. Is that intended for a whole SQL file? Proposal: yes, as asked.
9. Should tabs become spaces as well? Proposal: no.
10. Should the backtick and the acute accent count as apostrophes? Proposal: acute yes, backtick no (MySQL
    identifiers). Should values inside quoted SQL text also be changed? Proposal: yes.
11. "Middle to middle, underscore to underscore": is the table above what you meant?
12. Which SQL tools belong on the action bar? Proposal: dialect, quoted list, number list, insert rows, `IN`, convert.
