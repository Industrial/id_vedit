//! id_vedit (binary `vedit`): hash-anchored reads and edits for agents, as an
//! MCP server over stdio and the same tools as subcommands.
//!
//! The source is Voltaic on id_effect:
//! - `src/anchor.vlt`: anchors (`N#hh`), documents, hashes (pure).
//! - `src/ops.vlt`: edit ops checked against the file and applied (pure).
//! - `src/span.vlt`: where a definition ends, from vctx's extractor (pure).
//! - `src/ports.vlt`: the capabilities: files, the path policy, the terminal.
//! - `src/tools.vlt`: read, edit, write and symbol over the capabilities.
//! - `src/mcp.vlt`, `src/cli.vlt`: the MCP wire and the command line.
//! - `src/app.vlt`: the program; `src/memory.vlt`: in-memory capabilities (tests).
//! - `src/live.vlt`: the real capabilities and the entry point.
//!
//! `build.rs` compiles them into `OUT_DIR`, and these `include!`s are the only Rust in the library.

// Lints on the shape of Voltaic's emitted Rust, not on decisions in the source.
#![allow(
    clippy::collapsible_if,
    clippy::collapsible_else_if,
    clippy::needless_borrow,
    clippy::needless_borrows_for_generic_args,
    clippy::needless_return,
    clippy::no_effect,
    clippy::question_mark,
    clippy::redundant_closure,
    clippy::redundant_pattern_matching,
    clippy::unused_unit,
    clippy::while_let_on_iterator,
    clippy::unnecessary_to_owned,
    clippy::useless_conversion,
    clippy::non_octal_unix_permissions
)]

macro_rules! voltaic {
    ($($name:ident),*) => {$(
        pub mod $name {
            include!(concat!(env!("OUT_DIR"), "/", stringify!($name), ".rs"));
        }
    )*};
}

voltaic!(anchor, ops, span, ports, tools, mcp, cli, app, live);

#[cfg(test)]
voltaic!(memory);
