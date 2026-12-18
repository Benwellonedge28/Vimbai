# store.rs

**Contract:** TRUST5-109 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/store.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Expose scoped versioned compare-and-set with explicit durable or volatile profile. Outages are separate from absence.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

IdentityStoreUnavailable cannot report durable success.

## Acceptance fixture TRUST5-109-A1

Simulate CAS conflict and restart; old session cannot overwrite revocation.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 105 readiness rider: Bind recovery of federated auth to stable operation

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `2fec738e98efd2c7b29dc6409ee8a779a388fbd1`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Identity store owns provider mapping and audited session outcome.

**Typed input and preconditions:** ProviderId, PrincipalKey, AuthRequestId, new session epoch and audit evidence..

**Required result:** Resolve only same authorized operation outcome; new authentication follows approved provider and user mapping instead of implicit inheritance.

**Failure/no-effect boundary:** Unknown provider or collided mapping refuses. An ambiguous outcome cannot create a duplicate session.

**Acceptance cases (NotRun):**

- B105-23-A: Reauth for approved provider persists one scoped outcome and audit record.
- B105-23-B: Two equal display labels across unrelated providers do not merge authorities.
