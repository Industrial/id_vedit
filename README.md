# id_vedit

Checked reads and edits for agents: an MCP server over stdio (`vedit mcp`, or
`vedit` alone) and the same four tools as subcommands. It replaces Claude
Code's built-in Read, Edit and Write, and is never larger than them: `read`
answers exactly as Read does, and an edit names lines by number instead of
quoting them.

`read` shows lines as the built-in Read does, `N<TAB>text`:

```
1	fn main() {
2	    println!("hi");
3	}
```

`edit` names lines by those numbers, and they mean the lines `read` showed,
even after other edits to the file (the agent's own or anyone's). vedit keeps
what each `read` showed (the view) for the session; a line diff from that file
to the file now says where the lines went. A line that changed since it was
shown refuses the whole call, nothing is written, and the reply shows the
lines there now (a new view), so the agent can retry without reading again.
Numbers need no `read` at all: line numbers found by a search (grep, the built-in
Read, a compiler message) work too, because each op names its text (below).
The view is tried first, so numbers as `read` showed them keep their meaning
after edits; when the text is not there, the numbers are taken as they stand
in the file now, and the edit is written if the text is there.

A number alone could name the wrong line and still land, when the agent
miscounts on lines that did not change. So every op by line number also names
the text it expects there: `replace` and `delete` give `first` and `last`, the
exact text of the range's first and last line (`first` alone for one line), or
`old`, the whole range; `insert_after` gives `after`, the line it follows. Any
text that is not the file's there refuses the whole call and shows the lines
there now. An edit is therefore written only where the file has the named
text, as with the built-in Edit's `old_string`, and never costs more: `first`
and `last` are two lines of the range that `old_string` sends whole. A
property test sends random wrong numbers and checks exactly that.

```json
{"op": "replace", "from": "12", "to": "14", "first": "fn main() {", "last": "}", "text": "fn main() {}"}
```

`anchors` gives the hashed form instead, `N#hh|text` under a header with the
file hash; `edit` takes `N#hh` anchors without any view, which is what the
command line (one process per call) uses.

| Tool | Arguments | What it does |
|------|-----------|--------------|
| `read` | `path`, `lines` (`N-M`, `N`, `N-`), `around` (a line), `pages` (PDF), `anchors` | `N<TAB>text` lines, cut at 2000; images (png, jpg, gif, webp) as image content; PDFs as text per page (20 at most); notebooks as cells and outputs |
| `edit` | `path`, `ops` | `replace {from, to?, first, last?, text}` (or `old`), `insert_after {at, after, text}` (`at` `0`: the start), `delete {from, to?, first, last?}`; all ops name the file as read, applied together or not at all |
| `write` | `path`, `text`, `replaces?` | Creates a file; overwrites one the agent has read (or written) as it is now, or whose hash is `replaces` |
| `symbol` | `path`, `name`, `op?`, `text?`, `line?`, `anchors?` | `show`, `replace_body` (the whole definition), `insert_after` a definition by name |

An edit by line numbers answers with the line counts:

```
src/a.rs: 3 -> 4 lines
```

An edit by anchors adds the file hash and, per change, the fresh anchors of
the lines it wrote, cut back (anchors first, then hunks) to stay within the
built-in Edit's "The file PATH has been updated successfully.".

Writes are atomic (a temporary file in the same directory, the old file's mode,
then a rename) and refused when the file changed since it was read.

PDF text comes from [pdf-extract](https://crates.io/crates/pdf-extract) (pure
Rust); a page range without text (a scan) is refused, since vedit does not
OCR. Notebook cells are shown as `[cell N]` or `[cell N markdown]`, the source,
then `[out]` per output; images in outputs are named, not sent. Notebooks are
read, not edited (NotebookEdit stays).

## Policy

Every path goes through [vctx](https://github.com/Industrial/id_vctx)'s policy,
as a library: credentials are refused, paths outside the allowed roots are
refused, and every decision is written to vctx's audit log (paths, never
contents). A policy file that does not load stops vedit, as it stops vctx.

## Symbols

Where a definition starts comes from vctx's code index extractor
(`vctx::lang`), run on the file as it is now, so the range is never stale.
Where it ends is decided here: while brackets opened in the definition are
still open, or lines are blank or indented deeper; a closing line (`}`, `end`,
`fi` …) or a repeated name (a Voltaic equation) at the definition's own indent
still belongs.

## Use

```sh
vedit                                   # the MCP server on stdio
vedit read src/a.rs --lines 10-40 --anchors
vedit read paper.pdf --pages 3-5
vedit edit src/a.rs '[{"op":"delete","from":"12#qk","to":"14#a2"}]'
printf 'new text\n' | vedit write notes.txt --replaces cddc5b6b
vedit symbol src/a.rs main
```

Exit 0: done; 2: refused, failed or a bad command line (the reason on stderr).

## Tokens

`cargo test --test suite tokens -- --nocapture` runs five scripted edit tasks
both ways and counts the bytes of every tool input and answer (vedit: the real
binary, one MCP session; the built-in: Read's answer as measured on 310 real
answers, `N<TAB>text` lines plus the empty line after a final newline, and
Edit's `old_string` widened until unique). vedit is no larger on any task, nor
is its read answer or its edit reply on its own; the test fails if one is.

A property test (`tools.vlt`) checks `read` against the built-in's answer for
files of 1 to 200000 lines, line widths up to 400 bytes, and whole, partial,
single-line, tail and past-the-end ranges: never larger. Where both refuse a
range as too large for one answer, vedit's refusal is the shorter; that the
built-in's limit is in tokens (25,000) and vedit's in bytes (98,304) is the one
place the model is an assumption: on token-dense text (CJK, base64, minified
code) the built-in may refuse a range vedit still shows (#4).

## Development

```sh
devenv shell -- check       # fmt, clippy -D warnings, tests, cargo package
devenv shell -- check-nix   # alejandra, nix flake check
devenv shell -- coverage    # cargo llvm-cov, then id_vcov check against coverage.toml
devenv test                 # check and check-nix: the CI gate
```

## License

MIT
