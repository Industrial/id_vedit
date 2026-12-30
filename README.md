# id_vedit

Hash-anchored reads and edits for agents: an MCP server over stdio (`vedit mcp`,
or `vedit` alone) and the same four tools as subcommands. It replaces Claude
Code's built-in Read, Edit and Write.

`read` shows every line with an anchor, its number and a two-letter hash of its
text:

```
src/a.rs 3 lines #cddc5b6b
1#2u|fn main() {
2#n3|    println!("hi");
3#uz|}
```

`edit` takes those anchors. Every anchor is checked against the file as it is
now; one that no longer matches refuses the whole call, nothing is written, and
the reply shows the current lines around it with fresh anchors (and where its
hash went, when the line moved), so the agent never has to read the file again.

| Tool | Arguments | What it does |
|------|-----------|--------------|
| `read` | `path`, `lines` (`N-M`, `N`, `N-`), `around` (a line or anchor) | Anchored lines, cut at 2000 lines; images (png, jpg, gif, webp) as image content |
| `edit` | `path`, `ops` | `replace {from, to?, text}`, `insert_after {at, text}` (`at` `0`: the start), `delete {from, to?}`; all ops name the file as read, applied together or not at all |
| `write` | `path`, `text`, `replaces?` | Creates a file; overwrites one only when `replaces` is its current hash |
| `symbol` | `path`, `name`, `op?`, `text?`, `line?` | `show`, `replace_body` (the whole definition), `insert_after` a definition by name |

An edit answers with the new line count, the file hash and, per change, the
fresh anchors of the lines it wrote (not their text: the agent just sent it):

```
src/a.rs: 3 -> 4 lines #ca41ec12
@ -2,1 +2,2: 2#za 3#qy
```

Writes are atomic (a temporary file in the same directory, the old file's mode,
then a rename) and refused when the file changed since it was read.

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
vedit read src/a.rs --lines 10-40
vedit edit src/a.rs '[{"op":"delete","from":"12#qk","to":"14#a2"}]'
printf 'new text\n' | vedit write notes.txt --replaces cddc5b6b
vedit symbol src/a.rs main
```

Exit 0: done; 2: refused, failed or a bad command line (the reason on stderr).

## Tokens

`cargo test --test suite tokens -- --nocapture` runs five scripted edit tasks
both ways and counts the bytes of every tool input and answer (vedit: the real
binary; the built-in: Read's `cat -n` answer and Edit's `old_string` widened
until unique). vedit is no larger on any of them; the test fails if it is.

## Development

```sh
devenv shell -- check       # fmt, clippy -D warnings, tests, cargo package
devenv shell -- check-nix   # alejandra, nix flake check
devenv shell -- coverage    # cargo llvm-cov, then id_vcov check against coverage.toml
devenv test                 # check and check-nix: the CI gate
```

## License

MIT
