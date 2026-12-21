# MEMBERSHIP SPEC

**Proposed / NotRun.** [Named master path, line 1666](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1666); pinned Git blob 82a73329fd2510a2934da1a953842cf802d21679. [Reconciled owner design](../TENANCY-DESIGN.md) and [implementation gates](../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Determine stable membership identity, effective period and principal binding at authority cut.

## Ownership and preservation

Membership and exact Book association establish scoped tenant context only. Access Control and Security own permission and protection decisions. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Suspended membership remains historic but inadmissible for new action.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns effective membership timelines.

# Does not own

This file does not own durable journal effects, external payments or unrelated scope grants.

# Invariants

Revision 45 source observation at 2187ba166dcc (blob a6778c8a81c9f320e8e077223c56660514574413): Repository separates membership specification from association.
Proposed protected behavior: Record effective interval, membership status and revocation epoch; pending invitation does not count.

Observed pinned source `rust/crates/platform/tenancy/src/organisation.rs:268` (`pub fn members(`): Membership list returns recorded role, status and joined date as separate fields.

Reconciliation rule: A recorded member role and status remain historical descriptors, not independent proof of permission for a specific financial action.

# Integration

```text
verified scoped authority evidence
   ↓
effective membership timelines
   ↓
authorized effect and evidence owners
```

# Scalability

No semantic limit is imposed on eligible scopes, grants or evidence history. Apply bounded work budgets.

# Determinism

Pin immutable revisions and deterministic decision inputs.

# Resource safety

Use bounded Safe Rust work; never log credentials or wait on remote dependencies under write locks.

# Errors

Distinguish denied, incomplete, stale, unavailable and unknown effect.

# Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

# Testing

File-specific proposed acceptance (NotRun): Synthetic member M has a recorded role and a separate deny record for a document; administrative review preserves both without changing either.

Proposed acceptance IDs TA01, TA05, TA06 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
