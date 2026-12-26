# Design readiness register

**Verdict: the design set as a whole is not ready for implementation.** Measured on 2026-12-26 against
`ff290b295296e925c4f5a132b8335d0e56df04a1` plus the corrections listed below.

"Ready" here means the conditions in section 68 of `AGENTS.md`. A missing contract, an unresolved ownership decision or a
collision each keeps a crate out of that state. This page records facts and open decisions. It admits nothing.

## What was measured

| Measure | Result |
| --- | --- |
| Tracked files | 117,420, of which 115,451 are Markdown |
| Rust file specifications (`X.rs.md`) | 86,795; 1,198 sit beside a Rust file that exists |
| Rust files named in a master design's directory tree | 84,882 |
| Named files with no specification | 2,454, including 615 `mod.rs` |
| Specifications that mark their own tests `NotRun` | all but 96 |
| Module directories with neither a `mod.rs` nor a sibling specification | 494 |
| Specified crates with no `Cargo.toml` and no `Cargo.toml.md` | 44, plus `rust/tests/conformance` |
| Broken relative links | 0 |

Structure, paths, links, line citations and hashes were checked by script across the whole repository. The wording of the
specifications was sampled, not read in full: 96,153 of them share one ten-heading template, so their presence is not
evidence that the behaviour inside is complete.

## Decisions for the owner

**None is waiting.** [ADR-019](../decisions/ADR-019-specialist-common-crates.md) was accepted on 2026-12-26 and the boundary gate
enforces it. The sixteen specialist common crates keep their folders under `rust/crates/common/`, and `runtime` now lives in
`rust/crates/platform/runtime`. All seventeen may be created.

Settled from the designs' own text:

- **Identity.** `DOMAINS-IDENTITY-DESIGN.md` says it revises `IDENTITY-DESIGN.md`, so it governs. The earlier design is now its
  Part XXI. Capabilities only the earlier design covers, such as biometric evidence, fraud evidence, credentials, federation,
  monitoring, screening and sovereignty, are still required.
- **Alternative designs.** The seventeen common designs and the ledger-core design from `docs/reconciliation/` are now
  `RECONCILED-REQUIREMENTS.md` beside the designs they complete.
- **`common/contracts`** covers business agreements, not API contracts, so it does not conflict with ADR-003.

## Merged, not yet harmonised

Merging put each part's requirements in one place and lost none of them. It did not prove that the two halves agree. For the
eighteen parts with a `RECONCILED-REQUIREMENTS.md`, and for the earlier identity design, a person still has to compare the
requirements, choose one interface where both define one, and record each conflict. The 300 OVL findings in the
[reconciliation register](MASTER-ARCHITECTURAL-RECONCILIATION.md) are still marked pending.

Of the 119 file and directory contracts merged from the design overlay, only 32 describe source that has not changed since. Check
what the others say about existing behaviour against the code before relying on it.

## Missing file specifications

| Area | Named files with no specification |
| --- | --- |
| `rust/crates/application` | 1,261 |
| `rust/crates/domains/identity` | 322 |
| `rust/tests` | 287 |
| `rust/crates/common/internationalisation` | 73 |
| `rust/crates/kernel/ledger-services` | 56 |
| `rust/crates/platform/events` | 45 |
| `rust/crates/domains/budgeting` | 40 |
| `rust/crates/domains/costing` | 39 |
| `rust/crates/domains/banking` | 33 |
| `rust/crates/domains/audit` | 32 |
| `rust/crates/domains/analytics` | 30 |
| 26 other crates | 236 |

These were left as gaps. `AGENTS.md` forbids manufacturing documents to raise a completion percentage.

In the other direction, 2,870 specifications describe a file that no master tree names, chiefly in trade (1,208),
ledger-services (709) and ledger-core (502). For trade, the part of the tree sampled lists directories without their files.

## Conventions an implementer needs

- **`module-requirements.rs.md` specifies `requirements.rs`.** The safety gate rejects any file whose name starts with
  `requirements` and does not end in `.rs`, so 45 specifications carry a prefix. Create the Rust file under the name the
  master gives. Do not rename the specification.
- **`foo.rs` becoming `foo/mod.rs`.** 157 specifications sit beside an existing `foo.rs` and cite the master's
  `foo/mod.rs`. Move the file; never keep both, because Rust rejects the pair.
- **A `mod.rs` with no specification** declares exactly the files its master lists in that directory and holds no logic. This covers
  the 615 `mod.rs` files without one. A `mod.rs` that needs logic needs a specification first.
- **`Verified commit` lines are history.** They name the commit an author read, not the current state.

## Corrected in this pass

- 196 specifications cited a master line that declares something else. They now cite the right line.
- 809 specifications sat under a module their master does not give them to. They moved to the master's path, and the
  module lists they left were updated. A few still use the old module's name in prose; the path and master are correct.
- Six monetization specifications described a second copy of an existing target. Each now points to the authoritative one.
- Crate-root specifications were written for `public_finance` and `internationalisation`.
- The two `reassessment` specifications in domain identity, which Rust could not have built side by side, are now one.
- The Compose design states that ADR-007 governs its database, and `REPORT.md` is marked historical.
- `docs/reconciliation/`, `docs/design/` and `docs/trust-ci/` no longer exist. Their 600 files were moved or merged to one place per part;
  [the move table](../../rust/crates/common/docs/MOVED-FILES.md) lists every one, and the merge was checked line by line.
- Chat-tool residue was removed from 97 designs and 290 tracking parameters were removed from links.

## Known and left alone

- Sixteen masters still open with a "Worked for" line. Their SHA-256 is recorded by other
  files, so editing them would invalidate those records.
- 24 of the 227 hashes in `rust/crates/calculations/DESIGN-MANIFEST.json` no longer match. It is a data file, outside a
  documentation-only change.
- `infrastructure/compose/compose.yaml` still starts Neo4j, against ADR-007. That is a configuration change.
- `rust/crates/platform/identity/src/mfa.rs` accepts any six digits as a valid code. The file records this as a preserved
  behaviour. It must be replaced by real verification before anyone relies on it as a second factor.
