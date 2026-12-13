# Batch 217 — Collective foundational implementation qualification
Design-only consolidation of Batches 213–216, pinned source evidence 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. No fresh repository retrieval. Common frozen; Accounting independent; Ledger Core unchanged.

## Provider handoff matrix
| Provider | Required upstream qualification | Deliverable / rejection condition |
|---|---|---|
| Cargo.toml | E1 approval and refreshed HEAD | locked metadata; reject reverse dependencies |
| lib.rs | E2 metadata and E3 baseline | preserve exports; qualify legacy root helpers; reject unexplained API removals |
| money.rs | shared errors, precision and budgets | exact ingestion and signed allocation; reject silent defaults or nontermination |
| numbers.rs | rounding policy and resource budget | legacy parity and strict path separation; reject unbounded formatting |
| normal.rs | domain validation and approximation policy | reference error envelopes; reject unsupported exactness claims |
| clock.rs | temporal and error contracts | distinguish epoch and failure; injected replay time |
| dates.rs | validated civil date and checked arithmetic | roundtrip and calendar boundaries; reject fabricated dates |
| iso_currencies.rs | reference edition provenance | unique identities and reproducible catalogue; reject unverified edition |
| currencies.rs | Money and catalogue | exact conversion and explicit quantisation; reject unknown-code defaults on strict path |
| document_money.rs | lossless ingestion and currency identity | preserve exact rate lexemes; reject invalid versus missing collapse |
| ids.rs | temporal and identity contracts | restart/offline/concurrency collision policy; reject regenerated committed IDs |
| hash.rs | resource and encoding contracts | chunk invariance and checked length; reject digest changes |
| fx.rs | Money, currency, dates and rate provenance | exact differences and deterministic rate selection; reject fabricated rates |
| ledger.rs | Money and lossless ingestion | projection parity and stable order; reject authoritative posting duplication |

## Parallel work coordination
After entry approval and baseline, shared errors and resource contracts must be bound before strict numerical paths. Temporal, identity/crypto and reference-data work can proceed concurrently only where the existing graph and shared types permit; identity generation requiring time waits for qualified temporal inputs. Currency conversion waits for Money and catalogue; FX waits for currency, temporal and rate provenance; legacy projection waits for lossless ingestion. These are handoff constraints, not new admitted graph edges. G6 applies throughout. Integrate specialists and consumer migration only after relevant providers pass their existing acceptance criteria. Do not edit Accounting or Ledger Core to hide Common failures.

## Evidence and stop rules
Every handoff records commit, lock digest, toolchain, target, features, exact command, exit status, log digest and reviewer. Baseline failures remain recorded. Stop on conflicting type ownership, unqualified dependency, missing reference edition, monetary conservation failure, digest mismatch, unexplained compatibility break or resource exhaustion. Do not treat proposed tests as results. All E1–E6 and G1–G7 remain open. No candidate extension admitted. No production source changes or Rust execution.

## Inherited evidence digests
- `COMMON-ONLY-IMPLEMENTATION-ENTRY-CHECKPOINT.md` SHA-256 `be306b693c3026c6045ee133b7b43a733d93113e4c0da777e933a7d10dd68e07`
- `COMMON-NUMERICAL-IMPLEMENTATION-PREREQUISITE-QUALIFICATION.md` SHA-256 `1a9efc60bc818db160b0de7bc4da1409ac347ea643edf660e07cf20a01f05498`
- `COMMON-TEMPORAL-CURRENCY-REFERENCE-QUALIFICATION.md` SHA-256 `0bf26a7ffb3cc58eb6d4fd97b2094d30951c98f739dabec8e828299d4ac8bb45`
- `COMMON-IDENTITY-HASH-FX-LEGACY-PROJECTION-QUALIFICATION.md` SHA-256 `a1117a627a304875f2c379459761eb482ed751f2966ed9691329898fe2838f10`
- `COLLECTIVE-IMPLEMENTATION-HANDOVER.md` SHA-256 `46789d9415dd8c4f163901bf3f315e158281f2593b4ca976c13349832afaf66e`
- `COLLECTIVE-IMPLEMENTATION-SEQUENCING.md` SHA-256 `494c7bcbe321044f250fc11a924ad56bbc8d9e0224903b4f2786c4bf0b07454e`
