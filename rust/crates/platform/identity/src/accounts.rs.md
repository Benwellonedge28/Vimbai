# accounts.rs

**Contract:** TRUST5-103 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/accounts.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Bind account lookup to tenant and stable ID; initiate required factor challenge without minting session merely from password result.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

AuthenticationRefused uniformly conceals account existence.

## Acceptance fixture TRUST5-103-A1

Correct primary credential with pending factor yields challenge only and no bearer session.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 105 readiness rider: Preserve credentials without carrying active authority

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c2aa025346a886cf3ea95936e49554f5b9211a79`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Identity owns account state and MFA verification.

**Typed input and preconditions:** AccountId, State, protected VerifierRef, MfaState, IdentityEpoch and permitted credential transition..

**Required result:** Keep authorized stable identity and verify current factors before issuing post-cutover session; scope access to sensitive verifier evidence.

**Failure/no-effect boundary:** Password success does not pass MFA or reenable inactive account. Never add raw secret to operator evidence.

**Acceptance cases (NotRun):**

- B105-18-A: Migrated active MFA user gets a challenge, not a final session.
- B105-18-B: Migrated inactive account remains ineligible even after valid password.
