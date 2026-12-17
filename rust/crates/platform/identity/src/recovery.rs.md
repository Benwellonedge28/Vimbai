# recovery.rs

**Contract:** TRUST5-108 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/recovery.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Consume recovery verifier once with scoped challenge and receipt. Keep secret material out of logs and telemetry.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

RecoveryCodeAlreadySettled cannot create second decision.

## Acceptance fixture TRUST5-108-A1

Interrupted acknowledgment plus retry preserves one recovery decision.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 105 readiness rider: Prevent double redemption after cutover

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `309f0dcef6d4d75f7feaa65508ce998b8d9f0629`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Identity owns recovery material and authoritative redeemed state.

**Typed input and preconditions:** PrincipalId, RecoveryEpoch, protected hash reference, exact consumed marker and terminal receipt..

**Required result:** Preserve only approved storage of hashes and authenticated authoritative redemption state; compare receipt lineage once.

**Failure/no-effect boundary:** No plaintext export or recreation of consumed eligibility. Missing authoritative status blocks use.

**Acceptance cases (NotRun):**

- B105-22-A: Independently verified eligible code redeems once after approved migration.
- B105-22-B: Already consumed code remains blocked; restoring older source copy cannot reenable it.
