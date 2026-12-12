# File-type tools: SQL and text clean-up

Requirements EDT-13, EDT-14 and APP-8 in [SPECIFICATION.md](SPECIFICATION.md) say what is built.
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
- [ ] SQL-6 Convert a script to another dialect. Needed first: the source and target pairs that matter, and sample
  scripts. Plan: common constructs (row limit, identifier quoting, string joining, date and null functions, data
  types, auto-number columns), result in a new tab, unconverted places marked with a comment, no stored procedures.
- [ ] SQL-10 `UPDATE` statements from rows with a key column
- [ ] SQL-11 `IN` lists split at 1000 values for Oracle
- [ ] SQL-12 Rows as `SELECT ... UNION ALL`
- [ ] SQL-13 Quote and unquote identifiers
- [ ] SQL-14 Keywords to upper or lower case
- [ ] SQL-15 Format (indent) a statement
- [ ] SQL-16 Remove comments
- [ ] SQL-17 Script to program string and back
- [ ] TXT-7 Split lines at a delimiter; join lines
- [ ] TXT-8 Keep or delete lines that contain a text
- [ ] TXT-9 Count how often each line occurs
- [ ] TXT-10 Report of unusual characters
- [ ] JSON, XML and CSV tools
