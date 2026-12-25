# Changelog

Version = tag.

## Unreleased

## 0.1.0

Working version, only lightly tested, may change.

- Removed: the crate `fs-translation-module` (it only carried the sheet text by `include_str!`) and the committed `catalog/commands.json`: the module is a data package (module data mode), `commands.json` is generated at package time by `fs-blueprint` from `commands.toml`. The crate was never published; nothing depended on it.
- Added: `metainfo.xml`, `catalog/settings.toml` (empty declaration) and the CI and release callers of a sheet module (kind module, no binary).
- Removed: the build file a data package does not use (`.cargo/config.toml`; the repo has no Cargo) (AI-assisted by Claude Sonnet 5.5).
- Fixed: `metainfo.xml` named the provided contract `translation@0.0.1`; it names `translation@0.1.0`, the contract version of the sheet.
- Written with AI help, Claude Sonnet 5.5.

## 0.0.1

Working version, only lightly tested, may change.

- The module is a sheet (`commands.toml`) served by the object host: the kind `ShownText` (one named text) with its owned part `ShownLanguage` (one language of it: the pattern, the provenance, the version of the source text). The write words create, update, delete, restore and purge come from the host; the languages are written with their text by `update`.
- Written with AI help, Claude Sonnet 5.5.
