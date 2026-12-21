# ACCESS RESOLUTION SPEC

**Proposed / NotRun.** [Named master path, line 1669](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1669); pinned Git blob 82a73329fd2510a2934da1a953842cf802d21679. [Reconciled owner design](../TENANCY-DESIGN.md) and [implementation gates](../../../../../review/BATCH-042-IMPLEMENTATION-GATES.md).

## Required behavior

Resolve active membership and exact Book association before delegating grant enforcement.

## Ownership and preservation

Membership and exact Book association establish scoped tenant context only. Access Control and Security own permission and protection decisions. [Pinned reference](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md). Characterize existing admitted inputs/results before any replacement. Scope, exact semantics, version and owner evidence are required; no unqualified fallback. Unknown after a possible effect stays open and is resolved using the original identity, not a new commitment.

## Acceptance and stop condition

Member with no Book association cannot access the Book.

Use synthetic scoped records and compare the responsible owner before/after independently of transport. Read-only operations must not dispatch a business write. Keep the new profile disabled until acceptance plus refusal/compatibility evidence pass for the exact candidate.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/tenancy/specifications/ACCESS-RESOLUTION-SPEC.md:7](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/specifications/ACCESS-RESOLUTION-SPEC.md#L7).

Observed source: The pinned owner narrative states the quoted contract boundary. Existing bytes remain unchanged; archived requirements and proposed cases are design-only, not runtime proof.

Required boundary: Route resolution must report current organization eligibility independently of stored direct membership; Security owns policy decision, Tenancy does not issue a permit.

**File-specific proposed acceptance (NotRun):** Toy request refers to organization-owned Book with revoked membership and legacy direct row. Expected protected refusal, historical compatibility label retained, no new authority. TA01/TA02 NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns access path selection.

## Does not own

This file does not own durable journal effects, external payments or unrelated scope grants.

## Invariants

Revision 45 source observation at 2187ba166dcc (blob 274346ea8287c9173f1f1829ba0d01738396880f): Existing access-resolution specification sits in owning crate.
Proposed protected behavior: Require exactly one authority path for protected mode and expose legacy mode only as intentionally negotiated compatibility.

## Integration

```text
verified scoped authority evidence
   ↓
access path selection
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

Proposed acceptance IDs TA01, TA02 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---
