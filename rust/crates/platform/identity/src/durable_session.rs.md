# durable session.rs

**Contract:** TRUST5-106 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/durable_session.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Rotate and revoke using scoped durable generation and original operation; distinguish commit from transport response.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

SessionRotationUnknown resolves same operation, not new alias.

## Acceptance fixture TRUST5-106-A1

Crash after rotation then replay: old session unusable and original outcome resolved.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 105 readiness rider: Retain hosted session evidence without reviving restored sessions

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `0178a45be5b1e39ece1645c967760b841c278122`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Identity owns session status; adapter restores historical custody only.

**Typed input and preconditions:** SessionId, PrincipalId, credential epoch, valid fresh auth events, active/inactive status, step-up expiry..

**Required result:** A copied session remains an auditable historical reference. An active post-cutover session requires a new independently authorized current-session outcome.

**Failure/no-effect boundary:** Bearer material copied from old store cannot substitute for current active session. Preserve pinned dump deactivation.

**Acceptance cases (NotRun):**

- B105-20-A: Restored inactive session remains readable for eligible audit but cannot authorize requests.
- B105-20-B: Successful current authentication creates eligible current session independent from restored bearer.
