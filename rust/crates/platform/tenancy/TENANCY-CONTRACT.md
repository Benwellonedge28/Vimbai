# TENANCY CONTRACT

**Contract:** TRUST5-117 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 176](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L176).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Resolve tenant, organisation, membership and exact revision before returning scoped facts. Protect lifecycle mutations and revocation through current authority; Books/Identity/Security retain independent decisions.

## Boundary

Tenancy owns scoped lifecycle and membership, not access policy or legal/economic ownership.

## Failure

TenancyContextUnqualified blocks new protected action without inventing missing membership.

## Acceptance fixture TRUST5-117-A1

Revoke one of two memberships; unrelated scope remains valid and affected effect fails while history is preserved.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/tenancy/TENANCY-CONTRACT.md:7](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-CONTRACT.md#L7).

Observed source: The pinned owner narrative states the quoted contract boundary. Existing bytes remain unchanged; archived requirements and proposed cases are design-only, not runtime proof.

Required boundary: Preserve draft/proposed contract status. Exact tenant, Book association, current owner membership and independent Security decision are separate; legacy ordinary fallback is separately labelled and cannot grant protected access.

**File-specific proposed acceptance (NotRun):** Toy revoked org membership plus direct active Book row remains compatibility-only for eligible ordinary views; protected scope refused and no grant. TA01/TA02/TA04 NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns tenancy authority handoffs.

## Does not own

This file does not own durable journal effects, external payments or unrelated scope grants.

## Invariants

Revision 73 source evidence: Pinned source rust/crates/platform/tenancy/TENANCY-CONTRACT.md (blob e597ae7940629f7084b9daeaaefdbf4a12767e69): Tenancy has separate contract and design, maintaining organizational relationships rather than Book types.

Required behavior: Require one qualified active association, transactional owner protection and independent recovery authorization.

Revision 45 source observation at 2187ba166dcc (blob e597ae7940629f7084b9daeaaefdbf4a12767e69): Contract is separate from legacy access implementation.
Proposed protected behavior: Match association version at execution; inability to prove association is not permission to use a different boundary.

## Integration

```text
verified scoped authority evidence
   ↓
tenancy authority handoffs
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

Proposed acceptance IDs TA01, TA02, TA04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited. BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership. BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.


---




#### Revision 73: Book identity and authority evidence

Pinned source rust/crates/platform/tenancy/TENANCY-CONTRACT.md (blob e597ae7940629f7084b9daeaaefdbf4a12767e69): Tenancy has separate contract and design, maintaining organizational relationships rather than Book types.

Proposed: Require one qualified active association, transactional owner protection and independent recovery authorization.

Acceptance: BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited. BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership. BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.
