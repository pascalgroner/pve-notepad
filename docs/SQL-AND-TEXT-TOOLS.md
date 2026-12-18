# File-type tools: SQL and text clean-up

Requirements EDT-13, EDT-14, EDT-15 and APP-10 in [SPECIFICATION.md](SPECIFICATION.md) say what is built.
This page records the decisions and the open tasks.

## Decisions

| Topic | Decision |
| --- | --- |
| Menu and bar | Follow the tab's language: Markdown, SQL, later others. Other languages show neither. |
| Dialects | T-SQL, PostgreSQL, Oracle, MySQL, MariaDB, SQLite, ANSI SQL; chosen per tab in the status bar. |
| Initial dialect | `.pgsql`, `.psql`: PostgreSQL. `.pks`, `.pkb`, `.pls`, `.plsql`: Oracle. `.mysql`: MySQL. `.mariadb`: MariaDB. `.sql`, `.ddl`, `.dml`, `.tsql` and others: T-SQL. |
| Scope of a tool | The selected lines, or all lines without a selection. One undo step. |
| Escaping | A comma is never escaped. `'` is doubled; `\` is doubled for MySQL and MariaDB. |
| Splitting | Only insert rows and `INSERT` split; they ask for comma, semicolon or tab (preselected from the text). |
| Numbers | No quotes when every value of a column is a plain number without a leading zero; `NULL` stays; empty lines are skipped. |
| `IN` | Only the bracketed values are written, without column name, `IN` or `NOT IN`. |
| Trim | Both ends of each line, so indentation goes too. All file types. |
| Spaces | Tabs stay; zero-width characters are removed (joiners inside emoji stay). |
| Quotes | In SQL the backtick stays and a converted apostrophe inside a string is doubled; in other text the backtick is converted too. |
| Dashes | Every dash or minus becomes `-`, every underscore look-alike `_`; a dash never becomes an underscore. |

## Examples

```text
Abc        'Abc',          1        1,          Abc,cde    ('Abc','cde'),
Efg   ->   'Efg',          2   ->   2,          Xyz,g4d    ('Xyz','g4d')
Xyz        'Xyz'           3        3
```

## Tasks

### Done
- [x] APP-a Tool menu and action bar by the tab's language
- [x] APP-b Dialect switch in the status bar (kept while the tab is open)
- [x] SQL-1 Quoted list
- [x] SQL-2 Number list
- [x] SQL-3 Values that contain commas
- [x] SQL-4 Insert rows
- [x] SQL-5 Values for `IN`
- [x] SQL-6 Convert between T-SQL and PostgreSQL, result in a new tab
- [x] SQL-7 List back to plain lines
- [x] SQL-8 List on one line
- [x] SQL-9 `INSERT` statement from a header and rows (1000 rows each for T-SQL, one per row for Oracle)
- [x] TXT-1 Trim lines
- [x] TXT-2 Normalise spaces
- [x] TXT-3 Normalise apostrophes and quotes
- [x] TXT-4 Normalise dashes and underscores
- [x] TXT-5 Remove invisible and control characters
- [x] TXT-6 Typographic characters to plain

### Open
- [ ] SQL-18 Backlog: conversion for Oracle, MySQL, MariaDB, SQLite and ANSI SQL
- [ ] SQL-19 Better conversion: `DATEDIFF`, variables and `IF`, procedures and functions, temporary tables to `#name`, `UNPIVOT`, `OPENJSON` and `JSON_MODIFY`, `PIVOT` over a table without a source query, review with your scripts
- [x] SQL-10 `UPDATE` statements from rows with a key column (done with the CSV tools, EDT-18)
- [x] SQL-11 `IN` lists split at 1000 values for Oracle (EDT-22)
- [x] SQL-12 Rows as `SELECT ... UNION ALL` (EDT-22)
- [x] SQL-13 Quote and unquote identifiers (EDT-22)
- [x] SQL-14 Keywords to upper or lower case (EDT-22)
- [x] SQL-15 Format (indent) a statement (EDT-22)
- [x] SQL-16 Remove comments (EDT-22)
- [x] SQL-17 Script to program string and back (EDT-22)
- [x] TXT-7 Split lines at a delimiter; join lines (EDT-23)
- [x] TXT-8 Keep or delete lines that contain a text (EDT-23)
- [x] TXT-9 Count how often each line occurs (EDT-23)
- [x] TXT-10 Report of unusual characters (EDT-23)
- [x] XML tools: format, minify, validate with place, path at cursor, remove comments, escape (EDT-21)
- [x] CSV-1 CSV and TSV tools: format, trim, quotes per column, column order, check, SQL INSERT and UPDATE, JSON both ways, Excel files (EDT-18)
- [x] CSV-2 Sort rows by a column, keep or remove rows, align columns, lines with a wrong number of fields marked while typing (EDT-18)
- [ ] CSV-3 Later: table view (grid) of a CSV tab, find duplicate rows, split or merge columns
- [x] JSON-1 Format, minify, sort names, validate, path, string escaping, comments, JSON Lines (EDT-16)

### JSON proposals
- [x] JSON-2 Errors marked while typing, with the reason on hover
- [x] JSON-3 Outline tree of the document; click goes to the value
- [x] JSON-4 Array of objects to CSV and back
- [x] JSON-5 Rows of an array as SQL `INSERT` or `UPDATE` (the `IN` values come from the SQL tools after a query by path)
- [x] JSON-6 Query by path, result in a new tab
- [x] JSON-7 Decode the value at the cursor: three-part token, Unix time (Base64 is done, EDT-17)
- [x] JSON-8 Compare two documents regardless of order and layout
- [x] JSON-9 `.jsonl` files as JSON Lines
- [x] JSON-10 Validate against a JSON Schema (own checker for the common keywords)
