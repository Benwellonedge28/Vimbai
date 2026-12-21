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


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/durable_session.rs:13](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/durable_session.rs#L13).

Observed source: Pinned source declares durable session store boundary distinct from session verification and independently qualified scope usage.

Required boundary: Session-readiness report retains opaque session identity and independently recorded lifecycle/current-validity status; stored reference is not active authentication or owner authority. Preserve proposed TA04/TA11 as NotRun.

**File-specific proposed acceptance (NotRun):** A synthetic stored-session descriptor has historical existence marker and current qualification absent. Keep stored/unknown validity separate, no session creation, lookup, authentication or revocation.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/durable_session.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/durable_session.rs). Start at the pinned review anchor **fn generate_id**, line 6; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 74 source evidence: Pinned source rust/crates/platform/identity/src/durable_session.rs (blob 0178a45be5b1e39ece1645c967760b841c278122): The module exposes create_with_totp independently from create, along with active lookup and revoke.

Required behavior: Qualify durable session/factor evidence but do not equate it to a scope permission, recovery grant or external effect.

Revision 45 source observation at 2187ba166dcc (blob 0178a45be5b1e39ece1645c967760b841c278122): DurableSessions stores independently of bearer credentials and exposes recent TOTP expiry.

Proposed protected behavior: Check current session and proof epoch at protected action; expiry or rotation has no authority revival via stale cached token.

Revision 21, source observation at 2187ba166dcc (Git blob 0178a45be5b1e39ece1645c967760b841c278122): active validates actor, credential epoch, active bit and expiry; recent_totp_expiry separately binds current factor and expiry.

Proposed protected behavior: Only a durably current account/session pair may participate in protected operations. A session owner lookup or a displayed avatar is not active authorization. Use checked timestamps and separate credential-epoch and factor changes; fail closed at expiry and after rotation.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/durable_session.rs
   ↓
protected caller, owner, or authorized reader
```

## Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

## Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

## Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

## Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

## Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

Protected representation: Keep durable session ID, epoch, expiration and assurance evidence by reference; never serialize token or factor seed into logs.

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

## Testing

Proposed acceptance IDs TA04, TA11 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs BT03, BT12, BT16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.

IA74-01 (NotRun): An account recovery operation is interrupted after the owner consumes its validated proof. Expected: Original scoped operation returns its recorded result or stays unresolved. No second effect or restoration of unrelated access. IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history. IA74-10 (NotRun): Conditional rule returns compatibility allowed and an unsatisfied approval obligation. Expected: Keep existing response shape; qualified dispatch stays pending until satisfied current obligation and final Security decision.


---




---

## F1664 · rust/crates/platform/identity/src/durable_session.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/durable_session.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/durable_session.rs.md)

Source Git blob: 0178a45be5b1e39ece1645c967760b841c278122. Companion SHA-256: f74d73eceb7f7f618c6e03ed540de6c7d8106b3a70dc2cd96894e3b1f022ae4d.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [fn generate_id, L6](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/durable_session.rs#L6)
- [struct DurableSessions, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/durable_session.rs#L13)
- [fn new, L19](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/durable_session.rs#L19)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


#### Revision 74: Identity and permission qualification

Pinned source rust/crates/platform/identity/src/durable_session.rs (blob 0178a45be5b1e39ece1645c967760b841c278122): The module exposes create_with_totp independently from create, along with active lookup and revoke.

Proposed: Qualify durable session/factor evidence but do not equate it to a scope permission, recovery grant or external effect.

Acceptance: IA74-01 (NotRun): An account recovery operation is interrupted after the owner consumes its validated proof. Expected: Original scoped operation returns its recorded result or stays unresolved. No second effect or restoration of unrelated access. IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history. IA74-10 (NotRun): Conditional rule returns compatibility allowed and an unsatisfied approval obligation. Expected: Keep existing response shape; qualified dispatch stays pending until satisfied current obligation and final Security decision.
