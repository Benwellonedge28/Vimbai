# Design readiness register

**Verdict: the design set as a whole is not ready for implementation.** Measured on 2026-12-26 against
`ff290b295296e925c4f5a132b8335d0e56df04a1` plus the corrections listed below.

"Ready" here means the conditions in section 68 of `AGENTS.md`. A missing contract, an unresolved ownership decision or a
collision each keeps a crate out of that state. This page records facts and open decisions. It admits nothing.

## What was measured

| Measure | Result |
| --- | --- |
| Tracked files | 117,593, of which 115,624 are Markdown |
| Rust file specifications (`X.rs.md`) | 86,892; 1,198 sit beside a Rust file that exists |
| Rust files named in a master design's directory tree | 84,882 |
| Named files with no specification | 2,453, including 615 `mod.rs` |
| Specifications that mark their own tests `NotRun` | all but 96 |
| Module directories with neither a `mod.rs` nor a sibling specification | 494 |
| Specified crates with no `Cargo.toml` and no `Cargo.toml.md` | 44, plus `rust/tests/conformance` |
| Broken relative links | 0 |

Structure, paths, links, line citations and hashes were checked by script across the whole repository. The wording of the
specifications was sampled, not read in full: 96,153 of them share one ten-heading template, so their presence is not
evidence that the behaviour inside is complete.

## Blocking decisions for the owner

Nobody should create the affected crates until these are settled.

1. **Where the specialist common crates live.** Sixteen crates are designed under `rust/crates/common/`: actuarial,
   calendar, classification, commodities, contracts, currency, economic_events, financial_instruments, financial_math,
   internationalisation, jurisdiction, market_data, standards, statistics, units and valuation. The boundary gate
   (`rust/xtask/src/boundaries.rs`) recognises only `crates/common` itself, so each would be reported as unclassified.
   Rule R1 also forbids the common family any internal dependency, while several of these designs build on
   `vimbai_common` types such as `Money`. Either amend ADR-003 and the gate, or place these crates in another family.
2. **Where `rust/crates/runtime` lives.** The same gate has no family for it.
3. **Whether `common/contracts` should exist.** ADR-003 places published contracts in `contracts/` at the repository root.
4. **Which identity master governs.** `DOMAINS-IDENTITY-DESIGN.md` and `IDENTITY-DESIGN.md` both describe
   `rust/crates/domains/identity`. OVL-001 and OVL-175 in the reconciliation register await approval. Until then, 321
   files named by `IDENTITY-DESIGN.md` have no specification, and `lifecycle/reassessment` has two possible module roots.
5. **Whether the reconciliation designs replace the current masters.** `docs/reconciliation/` holds alternative masters
   for common and kernel crates. The repository's existing files stay authoritative until the owner says otherwise.

## Missing file specifications

| Area | Named files with no specification |
| --- | --- |
| `rust/crates/application` | 1,261 |
| `rust/crates/domains/identity` | 321 |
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
- **`Verified commit` lines are history.** They name the commit an author read, not the current state.

## Corrected in this pass

- 196 specifications cited a master line that declares something else. They now cite the right line.
- 809 specifications sat under a module their master does not give them to. They moved to the master's path, and the
  module lists they left were updated. A few still use the old module's name in prose; the path and master are correct.
- Six monetization specifications described a second copy of an existing target. Each now points to the authoritative one.
- Crate-root specifications were written for `public_finance` and `internationalisation`.
- Both `reassessment` specifications in domain identity now state the collision.
- The Compose design states that ADR-007 governs its database, and `REPORT.md` is marked historical.
- Chat-tool residue was removed from 97 designs and 290 tracking parameters were removed from links.

## Known and left alone

- Sixteen masters outside `docs/reconciliation/` still open with a "Worked for" line. Their SHA-256 is recorded by other
  files, so editing them would invalidate those records.
- 24 of the 227 hashes in `rust/crates/calculations/DESIGN-MANIFEST.json` no longer match. It is a data file, outside a
  documentation-only change.
- `infrastructure/compose/compose.yaml` still starts Neo4j, against ADR-007. That is a configuration change.
- `rust/crates/platform/identity/src/mfa.rs` accepts any six digits as a valid code. The file records this as a preserved
  behaviour. It must be replaced by real verification before anyone relies on it as a second factor.
