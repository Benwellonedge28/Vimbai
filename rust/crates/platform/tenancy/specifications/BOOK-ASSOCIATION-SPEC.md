# BOOK ASSOCIATION SPEC

**Proposed / NotRun.** [Named master path, line 1668](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1668); pinned Git blob 82a73329fd2510a2934da1a953842cf802d21679. [Reconciled owner design](../TENANCY-DESIGN.md) and [implementation gates](../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Bind BookRef to one admitted versioned tenant association before routing.

## Ownership and preservation

Membership and exact Book association establish scoped tenant context only. Access Control and Security own permission and protection decisions. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

A proposed re-association or same-name Book cannot alter active route.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


# Ownership

This file owns association semantics and succession.

# Does not own

This file does not own durable journal effects, external payments or unrelated scope grants.

# Invariants

Revision 45 source observation at 2187ba166dcc (blob b374d8975b8fdbda6cc012a91235e6b0dcb010ee): Repository documents association as an explicit lifecycle.
Proposed protected behavior: Require authorized handover and writer fence rather than deleting association to revive ordinary access.

Observed pinned source `rust/crates/platform/tenancy/src/organisation.rs:327` (`pub fn books_of(`): Organization reader returns associated Book records through a distinct listing function.

Reconciliation rule: Administrative Book association list distinguishes recorded ownership references from financial or document permission decisions.

# Integration

```text
verified scoped authority evidence
   ↓
association semantics and succession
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

File-specific proposed acceptance (NotRun): Synthetic organization O lists Book B and an independent permission record is absent; display B association without inferring permission for documents.

Proposed acceptance IDs TA02, TA03 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]
