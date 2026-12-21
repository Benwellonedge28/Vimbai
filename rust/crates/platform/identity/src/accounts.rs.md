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


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/accounts.rs:54](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/accounts.rs#L54).

Observed source: Pinned Identity source declares distinct user lifecycle status categories independently of role/access grants.

Required boundary: Account administrative summary preserves opaque subject identity, declared status edition and separately reported qualification; a lifecycle label alone does not authenticate, authorize or imply active session.

**File-specific proposed acceptance (NotRun):** Two fictitious account-reference descriptors share display name but distinct IDs and status labels. Keep states distinct, neither gets a grant or login; no user data or action.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/accounts.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/accounts.rs). Start at the pinned review anchor **const CAPABILITIES**, line 26; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/accounts.rs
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

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

## Testing

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1659 · rust/crates/platform/identity/src/accounts.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/accounts.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/accounts.rs.md)

Source Git blob: c2aa025346a886cf3ea95936e49554f5b9211a79. Companion SHA-256: 1b94608285907132a696cb124faae00c1082a5745c85542b275cccfada2c7e76.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const CAPABILITIES, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/accounts.rs#L26)
- [enum UserStatus, L54](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/accounts.rs#L54)
- [fn as_str, L62](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/accounts.rs#L62)

Local test declarations located: 16; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.
