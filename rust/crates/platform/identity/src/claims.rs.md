# claims.rs

**Contract:** TRUST5-104 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/claims.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Validate mandatory typed issuer, audience, subject and time claims from verified tokens before mapping to principal scope.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

RequiredClaimInvalid denies duplicates and wrong types.

## Acceptance fixture TRUST5-104-A1

Duplicate required claim creates no local session.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 105 readiness rider: Map federation by issuer and subject

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c0f58670583816fc347bc4f043481436e6b6b823`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Identity owns approved mapping independent from transport input.

**Typed input and preconditions:** ProviderId, verified issuer/audience/subject, ClaimsPolicyRevision, BookScope at authorization stage..

**Required result:** Use one stable principal from provider-qualified mapping, then independently resolve supported authority.

**Failure/no-effect boundary:** No email-only merge, stale policy or unverified assertions qualify.

**Acceptance cases (NotRun):**

- B105-19-A: Verified same issuer and subject requalify canonical principal under unchanged mapping.
- B105-19-B: Same email from a different provider remains distinct or unresolved.
