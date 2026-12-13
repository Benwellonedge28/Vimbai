# Common consumer migration — Batch 40

Status: proposed; source search evidence at commit a8b5ac33941a5a008718c45c6771f0d78de503d3. Search excerpts are not a complete dependency graph. No source changes or executed Rust tests.

## Evidence and migration contracts

| Existing repository path | Observed interface | Migration and acceptance |
|---|---|---|
| rust/crates/domains/receivables/src/sales_ledger.rs | replayed_balances, day_of, Money | Typed debtor movement projection; propagate invalid entry errors; preserve first-seen ordering and exact balances. |
| rust/crates/domains/payables/src/purchases_ledger.rs | replayed_balances, day_of, Money | Same shared projection contract, creditor-specific direction mapping; no duplicate engine. |
| rust/crates/domains/banking/src/currency.rs | RateTable::new, Rate::new, seed_defaults | Versioned rate observations; reject invalid records rather than filter them silently; verify default provenance before use. |
| rust/crates/domains/accounting/src/fx_settlement.rs | fx::difference | Preserve exact signed arithmetic; accounting owns recognition and posting. |
| rust/crates/domains/accounting/src/fx_revaluation.rs | fx::difference | Preserve signed differences and historical rate evidence. |
| rust/crates/adapters/database/src/read.rs | Money, normal::payload_text | Move payload parsing to neutral wire boundary without introducing calculation-to-database dependency. |
| rust/crates/adapters/database/src/amounts.rs | Money | Verify exact round trips and reject malformed amounts. |
| rust/crates/calculations/market_risk/src/lib.rs | normal re-export | Keep compatibility facade; delegate distributions to one statistics implementation. |
| rust/crates/calculations/treasury_fx/src/lib.rs | normal functions re-export | Keep facade; separate distribution and pricing authority. |
| rust/crates/calculations/treasury_fx/src/options.rs | normal | Validate model inputs and numerical error budgets. |
| rust/crates/calculations/treasury_fx/src/exotics.rs | norm_cdf, norm_pdf, py_round | Test tails and distinguish approximate estimates from exact monetary settlement. |
| rust/crates/calculations/advisory/src/lib.rs | normal::payload_text | Replace misplaced helper through compatibility adapter. |
| rust/crates/domains/partnerships/src/figures.rs | Money, store::read::decimal | Preserve exact decimal values through allocation and persistence. |
| apps/flutter/lib/core/api/amount.dart | Money wire representation documented | Verify actual parser and six-place wire policy; test values beyond binary float precision. |

## Ordered migration gates

1. Pin full repository tree and Cargo.lock; enumerate all imports, re-exports, feature combinations and indirect consumers. Search evidence is only a seed inventory.
2. Read full consumer implementations and tests; classify authoritative versus compatibility paths. Record current behavior including errors.
3. Introduce checked interfaces alongside existing APIs. Keep Money type identity; specialist crates must not depend on a facade that depends back on them. Verify DAG with cargo metadata.
4. Migrate one consumer group at a time. No domain-to-domain dependency. Application coordinates policy and ledger commands. Projection never becomes posting authority.
5. Verify golden vectors, malformed input, negative and oversized amounts, allocation conservation and termination, historical FX, invalid dates, snapshot replay and wire round trips. Run workspace tests and lint with pinned toolchain; record commands, commit and results.
6. Remove legacy interfaces only after complete consumer inventory, compatibility window and passing tests. Roll back by restoring facade routing, never by rewriting posted ledger history.

## ADR conflict

Repository docs/domains/accounting.md and docs/domains/banking.md attribute rate selection to Common under ADR-012. Proposed separation of accounting policy from arithmetic requires reading ADR-012 and formally superseding or reconciling it before moving policy. Do not silently override existing architecture.

## Qualification

D4 remains unverified. No claim of complete consumer coverage, successful compilation, or production readiness. Original specialist designs remain to be compared against working designs.


## Batch 41 - ADR reconciliation

See assurance/ADR-RECONCILIATION.md under Common for proposed successor policy boundaries and acceptance gates. ADR-012 remains accepted and unchanged; preserve legacy behavior until formal approval. ADR-013 and MONEY.md constraints remain mandatory. No D4 promotion.


## Batch 58: Implementation sequencing

See Common assurance/IMPLEMENTATION-SEQUENCING-QUALIFICATION.md for W00-W10, prerequisite gates, consumer compatibility and rollback. Commodities is included in W04. Wave ordering is proposed; resolved dependency graph, exact FC/OVL wave mapping and executable qualification remain pending. No source or Ledger Core design changes.


## Batch 68 — Interoperability
IC-04/08/10 require legacy decoder retention, explicit external mappings and staged offline activation; no adapter migration claimed. See `assurance/INTEROPERABILITY-QUALIFICATION.md` (relative to Common root).


## Batch 72 policy qualification
CP-05/06/10 require inventory of variance, FX threshold and secret helper consumers before replacement. See `assurance/CONFIGURATION-POLICY-EXTENSIBILITY-QUALIFICATION.md`.


## Batch 75 — Migration qualification

Treasury FX reexports six Common symbols; inventory downstream paths before moving them. MR-04 and MR-08 require malformed input rejection and first appearance ordering. See `assurance/MIGRATION-LEGACY-RETIREMENT-QUALIFICATION.md` relative to Common root.


## Batch 98 - Consumer migration evidence
Fresh pinned Treasury FX exports, Ledger Core manifest and Wire manifest reviewed. See assurance/COLLECTIVE-CONSUMER-MIGRATION-REVIEW.md for consumer-specific migration gates and acceptance cases. Preserve canonical type identity and historical ledger bytes; no source changes, executable verification or prerequisite promotion.


## Batch 119 — Consumer migration qualification

See `assurance/COLLECTIVE-CONSUMER-MIGRATION-QUALIFICATION.md` relative to Common root. Nine evidence-labelled consumer cohorts; fresh document_money source confirms lossy numeric rate decoding and malformed-as-absent behaviour. Require exact lexeme, qualified currency pair, historical schema, read-only shadow comparison, explicit cutover and rollback without rewriting commitments. 604 reference assertions passed; no Rust or consumer cutover qualification. Existing registers and Ledger Core unchanged.


## Batch 141 — Consumer compatibility

Fresh Ledger Core manifest confirms direct Common dependency and lib/cdylib targets; actual imports and ABI remain unverified. Nine cohort-specific stop conditions and recovery requirements recorded in `assurance/CONSUMER-COMPATIBILITY-CUTOVER-QUALIFICATION.md`. Zero cutovers admitted. No changes to Ledger Core, canonical register or dependency status.
