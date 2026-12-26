# Agents File

## Architecture

Message definitions are written in a custom DSL (`wowm`) and compiled to Rust (plus other outputs) by `wow_message_parser`.

- `wow_message_parser/wowm/{login,world}/**/*.wowm`: the source of truth. Subdirectory layout is purely organizational.
- `wow_message_parser/src`: `parser/` (pest grammar `auth.pest`), then printers: `rust_printer`, `doc_printer`, `ir_printer`, `wireshark_printer`, `wowm_printer`, `ember_printer.rs`.
- **Generated, committed outputs**: `wow_login_messages/`, `wow_world_messages/src/world`, `intermediate_representation.json`, `wowm_language` docs, etc. Never hand-edit generated files; edit the `.wowm` (or the printer) and regenerate. Hand-written code in `wow_world_messages` lives in `src/manual`, `helper`, `traits`, `util`.
- `wow_world_base`: shared hand-written types/enums (`Class`, `Race`, ...) used by the generated crates.
- `wowm_language`: mdbook documenting the language spec (`src/spec/lang-spec.md`, `contribution-quick-start.md`, `versioning-with-tags.md`).
- `examples/*`: example servers/clients (workspace members) that must compile against the generated libs.
- Versions (1.12 vanilla, 2.4.3 tbc, 3.3.5 wrath) are selected per-definition with tags like `versions = "1 2"` (see `versioning-with-tags.md`); crate Cargo features gate each expansion.

## Commands

- `cargo gen` will generate files from the source of truth.
- `cargo test --all-features --workspace` will test all files.
- `cargo overwrite` will overwrite the unit test files.
- `jtd-validate intermediate_representation_schema.json intermediate_representation.json
` validates the JSON schema.

Parser env vars: `WOWM_WIRESHARK` (path to wireshark `epan/dissectors`, rewrites `packet-woww.c`/`packet-wow.c`), `WOWM_SQLITE_DB_PATH`, `WOWM_PRINT_TEST_ERRORS`, `WOWM_ONLY_PRINT_NAME_OF_SINGLE_MESSAGE`.

## Conventions

- Typical workflow: edit `.wowm` → `cargo gen` → `cargo test` → commit sources and generated output together.
- Small messages keep all versions in one `.wowm` file; large ones are split with a version suffix (e.g. `smsg_update_object_3_3_5.wowm`).
- Message definitions use `smsg`/`cmsg`/`msg` + opcode, `enum`/`flag`/`struct` with trailing `{ versions = "..."; }` blocks; `///` doc comments carry through to generated Rust docs and the mdbook.
- `cargo gen` prints unimplemented messages per version; it is expected output, not an error.
- `#tag_all` at the top of a file applies the tag to all objects in the file.

