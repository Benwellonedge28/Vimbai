# MEMBERSHIP REGISTRY CONTRACT

**Proposed / NotRun.** [Named master path, line 1851](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1851); pinned Git blob 82a73329fd2510a2934da1a953842cf802d21679. [Reconciled owner design](../../../TENANCY-DESIGN.md) and [implementation gates](../../../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Maintain one scoped canonical membership record and resolve receipts by original action.

## Ownership and preservation

Membership and exact Book association establish scoped tenant context only. Access Control and Security own permission and protection decisions. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Retry after lost activation response returns original accepted result once.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.
