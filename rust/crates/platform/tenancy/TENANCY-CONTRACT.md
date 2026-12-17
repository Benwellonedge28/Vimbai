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
