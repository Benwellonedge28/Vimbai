# capital model

**Proposed / NotRun.** [Named master path, line 1827](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/EQUITY-DESIGN.md#L1827); pinned Git blob 36e661a2e3a25693557ef92153e225f5cb91988c. [Reconciled owner design](../../EQUITY-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Distinguish authorized, issued, subscribed and paid-up amounts and share units.

## Ownership and preservation

Equity holdings and capital lifecycle evidence are not posted accounting. Preserve share rules, exact units, effective/recorded dates and history. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/EQUITY-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Paid-up amount cannot be inferred from authorized share count alone.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.
