# Checklist: fs-module-translation

Idea: the ONE store of shown texts on a machine: a text is one record with all its languages inside (CUT-text-objects.md, Addendum 1).

These are the open items for this repo.

- [ ] Slice 1 (TA-1 kind, TA-2 store and read): the kind ShownText with its owned part ShownLanguage as a sheet on the object host; sheet written 22.12.2026. Open: run it on a host WITH owned parts (version named by C5; 0.2.0 and 0.3.0 have none, it comes later without a date; the sheet's `host` line is fixed when it is known): the same gate as the movie module, because ShownLanguage is an owned part.
- [ ] Before the first tag: `name` is UNIQUE across ShownText records, a second create with the same name is refused (NOT enforced today: the sheet has no predicate for it, it waits for the host predicate card at fs-kernel-object-host and for owned parts); kit row on the real host.
- [ ] Before the first tag: within one ShownText at most ONE ShownLanguage per language, a second part with the same language is refused on update (NOT enforced today: waits for the host predicate card and for owned parts); kit row.
- [x] Before the first tag (G1): the `host` line of `commands.toml` says `>= 0.3`, which is not true for owned parts; name the host version with owned parts (as the movie module's T1) when C5 names it. (22.12.2026: host line now >= 0.3.3, kit green 24 rows)
- [ ] Before the first tag (G3): `provenance` is a FREE parameter today, so a person could write `package` or `community` and the later trust rule (TA-4) would believe it. It must be STAMPED: `person` when a person updates, `package` only by the installer's import run, `machine` only by a marked run (the host's stamped-field card, or a native). Until then NO rule may read `provenance`.
- [ ] Slice 2: the merge of imported texts as rule objects (FirstSays: Checked, Same, Fresh, UpstreamOnly, UpstreamUnchanged, BothChanged), the stored conflict, the ONE command `translation.choose` (take = ours / theirs / written); needs natives, so the hybrid start of host 0.3.0. A `machine` provenance never outranks a person's or a package's text (merge rule).
- [ ] When the multilingual basic type and TX-8 (language-map storage) land: the ShownLanguage parts collapse into one `Line` field; readers do not change.
- [ ] "Outdated" is a read rule (a language whose `sourceRevision` differs from the digest of the source pattern); build it as a read, never stored twice.
- [ ] The capability `translation` (module topic of this module) is not on the list `crates/fs-interfaces/data/capabilities.txt` (the topic `texts` is the wiki): a card at fs-kernel-interfaces (C6) before the first tag; `provides` of the sheet names it.
- [ ] Trust and guarded names (TA-4, security, FULL Opus review), the exchange formats AS2, XLIFF, PO (TA-6..TA-8, parsers of foreign bytes) and the installer path (TA-10b): later packages, not slice 1.
- [ ] Texts of the module are text objects from the first line (done: texts/en.mf2, de.mf2); the German words get a proofread.
- [ ] Before the first tag: release caller, metainfo and the semver workflow for a sheet-only module package (no own binary).
- [ ] First CI run on the branch head (fmt, clippy, tests, the windows job).

Prepared with the help of an AI assistant (Claude).
