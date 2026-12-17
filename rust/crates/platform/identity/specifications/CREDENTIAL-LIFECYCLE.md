# CREDENTIAL LIFECYCLE

**Proposed / NotRun.** [Named master path, line 2391](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L2391); pinned Git blob 28564638e928640e2766dbc0ff0af919a30a0898. [Reconciled owner design](../PLATFORM-IDENTITY-DESIGN.md) and [implementation gates](../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Version credential activation, retirement and replacement against account and current revocation state.

## Ownership and preservation

Platform Identity proves principal/admission evidence, not legal party, tenant membership, grant or financial entitlement. Maintain legacy capability boundaries until a versioned migration qualifies. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Old rotation approval cannot activate after account revocation.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.
