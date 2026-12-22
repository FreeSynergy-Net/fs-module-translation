# fs-module-translation

The Translation module: the ONE store of shown texts on a machine. A text a person reads is ONE record with a name (for example `common.new`) and every language it exists in inside it: the kind `ShownText` with an owned part `ShownLanguage` per language (its pattern, where it came from, the version of the source text it was made from). The module is a sheet (`commands.toml`) served by the object host; it has no code of its own.

## Status

Working version, only lightly tested, may change. Slice 1: the kind and its host words (create, update, delete, restore, purge); the languages are written with their text by `update`. Not here yet: the merge of imported texts and the one command `translation.choose` (slice 2), trust and guarded names, the exchange formats (AS2, XLIFF, PO) and the installer path. The plan is `CUT-text-objects.md` (Addendum 1) of the project's ideas.

| crate | what |
|---|---|
| `fs-translation-module` | the catalog (`data/commands.json`, generated from `commands.toml`) and the tests that read it |

## Part of FreeSynergy

FreeSynergy is a family of programs that are free for everyone and keep your data yours. The documentation, the manifesto and the overall plan live in [fs-documentation](https://github.com/FreeSynergy-Net/fs-documentation).

## AI participation

This repo was prepared with the help of an AI assistant (Claude, by Anthropic). Texts and plans written by it are marked as such, and a person reviews what is published.
