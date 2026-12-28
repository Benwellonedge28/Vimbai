# Market Data — original closure review (Batch 88)

Proposed design, not D4. Fresh retrieval: rust/crates/common/market_data/MARKET-DATA-DESIGN.md at a8b5ac33941a5a008718c45c6771f0d78de503d3, blob bae53cddb130fea9e866167b79fc828ba6ac73ac. Opening 15,000 characters reviewed; embedded historical commit 5dee2ba5ac2c3365464422ec540243aaed6d05e4 is not fresh consumer evidence. Original design reports fixed eleven-currency USD-base table, missing timestamps and provenance, zero fallback, fixed rounding and 2,000-record portfolio retrieval. Reinspect consumers before migration.

## Ownership and traceability
Traceability is CO-18 / DA-33 and OVL-050/052/066/105/151/200 from MARKET-OBSERVATION-SELECTION-CONTRACT. No status changes. Market Data owns immutable observation identity, quote kind, source, revision, quality and deterministic selection; Currency, Units, Calendar and instrument/commodity foundations own referenced semantics. Financial Mathematics owns curve construction; Valuation owns measurement; Accounting owns rate purpose; Banking approval under ADR-012 remains separate. Integrations acquires, Platform Events delivers, Database persists, Sync replicates, Security authenticates. No network client, ledger or accounting engine in pure foundation.

## Selection contract
Inputs include subject, base/quote orientation, unit, venue, source, observation/publication/acquisition times, revision lineage, snapshot, knowledge cutoff and versioned selection policy. Filter eligible observations before applying policy. Equal-priority conflicting values return ambiguity; no arrival-order tie-break. Preserve raw precision and source licensing; do not imply manual entry is independently verified. Distinguish published curve from constructed curve and observed price from model estimate. No implicit clock, rate, interpolation or freshness threshold. Streaming transport handles sequence gaps and backpressure; semantic validation handles duplicates and conflicting revisions. Offline selection uses pinned snapshots and explicit staleness status. Historical reproduction records policy and selected observation IDs, not merely numerical result.

## Acceptance vectors (proposed, not executed)
| Case | Expected result |
|---|---|
| EUR/USD 1.25 | Reciprocal USD/EUR 0.8 with derived provenance |
| Zero or negative FX rate | Reject |
| Missing quote | Unavailable, never parity or zero |
| Equal-priority conflicting quotes | Ambiguous |
| Input permutation | Identical selection result |
| Correction published after cutoff | Excluded from historical selection |
| Offline stale quote | Explicit stale status under declared policy |
| Price per tonne versus kilogram | Require validated conversion |
| Different commodity grades | No implicit substitution |
| Published versus fitted curve | Distinct provenance and type |
| Duplicate stream message with altered payload | Conflict, not overwrite |
| Resource budget exhausted | Typed incomplete/failure, no authoritative partial result |

## Migration gates
Reinspect treasury FX, investment monitoring and Common FX consumers; quarantine hardcoded rates from authoritative posting, preserve legacy historical evidence, migrate to sourced snapshots and approved policy. Verify source licensing, canonical decoding, deterministic selection, independent replay, dependency admission and all existing candidate file prerequisites before D4. No tests executed; no new FC or dependency edges. Ledger Core unchanged.
