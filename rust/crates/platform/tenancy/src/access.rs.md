# access.rs

**Contract:** TRUST5-118 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/src/access.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/tenancy/TENANCY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Resolve relationship facts and exact revision bound to actor, tenant, Book and declared purpose; decision ownership stays with Security.

## Boundary

Tenancy owns scoped lifecycle and membership, not access policy or legal/economic ownership.

## Failure

MembershipContextUnverified blocks issuing a positive fact.

## Acceptance fixture TRUST5-118-A1

Known principal removed before qualification; prior membership proof no longer qualifies a protected effect.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 105 readiness rider: Preserve authoritative membership path

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `22d3f9c9327ecea110089c7b9fb6470b831da5af`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Tenancy owns membership and scope; authorization consumers use current proof.

**Typed input and preconditions:** BookId, optional OrganizationId, ActorId, MembershipCut and current epochs..

**Required result:** For pinned compatible paths use active organization membership on attached Books, direct active Book membership only when unattached; require new authority proof after migration.

**Failure/no-effect boundary:** No fallback from inactive organization membership to stale direct grant.

**Acceptance cases (NotRun):**

- B105-14-A: Attached Book and active eligible organization membership retains its qualifying membership route.
- B105-14-B: Attached Book with inactive organization membership and active direct membership is refused on that path.
