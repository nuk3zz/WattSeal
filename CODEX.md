# WattSeal Codex Guide

## Project conventions

- Keep the upstream GPL-3.0 license, authorship, and Git history intact.
- Treat this repository as a Sri Lankan adaptation of
  `Daminoup88/WattSeal`; do not imply that the fork is the original project.
- Follow the existing Rust 2024 style and run `cargo fmt` plus relevant tests
  before publishing.
- Keep tariff and billing domain logic in `common/src/billing.rs`, translated
  user-facing copy in `ui/src/translations.rs`, and view composition in
  `ui/src/pages/`.
- Never reinterpret a legacy fixed USD/kWh value as LKR. Schema migrations must
  replace it with the automatic Sri Lankan billing marker.
- Freeze each completed period's calculated cost and tariff version.
- Prefer small, typed changes over duplicated country-specific UI branches.
- Name Rust items in `snake_case`/`PascalCase` according to standard Rust
  conventions and use descriptive English names.

## Knowledge base

- Store curated architecture, data-model, flow, and localization notes as
  Markdown pages in `knowledge/`.
- Each page must state its scope, source files, and any assumptions that could
  become stale.
- Cross-link related pages using relative Markdown links.
- Keep raw external notes, logs, and source drops in `raw/`; do not treat them
  as implementation truth until they are summarized and checked into
  `knowledge/`.

## Processing raw inputs

1. Identify the source, retrieval date, and whether it is authoritative.
2. Preserve the original material in `raw/`.
3. Extract only verified facts into an appropriate `knowledge/` page.
4. Record units, effective dates, limitations, and links to source material.
5. Update affected code only after reviewing `CODEX.md`, `learnings.md`, and
   the relevant knowledge pages.
6. Record the outcome, failed approaches, and validation in `learnings.md`.
