# financial data authority

**Proposed / NotRun.** [Named master path, line 2272](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/FINANCE-DESIGN.md#L2272); pinned Git blob b81c4ea0fafdb19fec38fec51fa3865578b8b903. [Reconciled owner design](../../FINANCE-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Bind authoritative source observation ID, vintage, currency and approved access cut before including it in planning evidence.

## Ownership and preservation

Finance owns advisory plans and projections, not rule-making, settlement or Ledger. Preserve exact base facts, assumptions, qualified computed results and scenario labels. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/finance/FINANCE-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Same label with stale or cross-scope observation refuses; neither missing data nor a forecast becomes actual ledger balance.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.
