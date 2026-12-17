# security model

**Proposed / NotRun.** [Named master path, line 1830](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/EQUITY-DESIGN.md#L1830); pinned Git blob 36e661a2e3a25693557ef92153e225f5cb91988c. [Reconciled owner design](../../EQUITY-DESIGN.md) and [implementation gates](../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Separate Share Register admission, approval and execution from holder or login identity.

## Ownership and preservation

Equity holdings and capital lifecycle evidence are not posted accounting. Preserve share rules, exact units, effective/recorded dates and history. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/equity/EQUITY-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

A verified login without register access cannot infer holder existence.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.
