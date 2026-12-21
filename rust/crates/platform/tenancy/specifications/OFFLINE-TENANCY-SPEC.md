# OFFLINE TENANCY SPEC

**Proposed / NotRun.** [Named master path, line 1671](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1671); pinned Git blob 82a73329fd2510a2934da1a953842cf802d21679. [Reconciled owner design](../TENANCY-DESIGN.md) and [implementation gates](../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Treat cached scope as provisional evidence and reconcile under current active association.

## Ownership and preservation

Membership and exact Book association establish scoped tenant context only. Access Control and Security own permission and protection decisions. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Old scope does not authorize publication after tenant suspension.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/tenancy/specifications/OFFLINE-TENANCY-SPEC.md:7](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/specifications/OFFLINE-TENANCY-SPEC.md#L7).

Observed source: The pinned owner narrative states the quoted contract boundary. Existing bytes remain unchanged; archived requirements and proposed cases are design-only, not runtime proof.

Required boundary: A cached membership revision is historical/provisional and cannot become qualified active writer permission after revocation or reconnect; independent owner result needed.

**File-specific proposed acceptance (NotRun):** Toy cached active M1 followed by current revoked M2; preserve M1 historical and M2 current revoked. No restored or synchronized member activation. TA04/TA07 NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns offline access qualification.

## Does not own

This file does not own durable journal effects, external payments or unrelated scope grants.

## Invariants

Revision 45 source observation at 2187ba166dcc (blob 27e53619e9da44b0fcb58a0c854d7284b9d1d75c): Offline tenancy has a separate contract from online membership.
Proposed protected behavior: Connectivity loss cannot extend scoped grants or credential freshness; keep drafts provisional and reconnect through current authority.

## Integration

```text
verified scoped authority evidence
   ↓
offline access qualification
   ↓
authorized effect and evidence owners
```

## Scalability

No semantic limit is imposed on eligible scopes, grants or evidence history. Apply bounded work budgets.

## Determinism

Pin immutable revisions and deterministic decision inputs.

## Resource safety

Use bounded Safe Rust work; never log credentials or wait on remote dependencies under write locks.

## Errors

Distinguish denied, incomplete, stale, unavailable and unknown effect.

## Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

## Testing

Proposed acceptance IDs TA04, TA07 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
