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


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/recovery.rs:141](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/recovery.rs#L141).

Observed source: Pinned recovery module exposes a representation-shape compatibility boundary, not independently verified recovery acceptance.

Required boundary: Recovery report must distinguish candidate format/category and externally confirmed eligibility, disposition and session result; recognition of a shape does not prove a valid recovery credential. No actual code values, issuance or consumption instructions. Historical TA06/TA12 remain NotRun.

**File-specific proposed acceptance (NotRun):** A fabricated recovery-request summary has candidate-format label but no external verification or owner outcome. Keep pending/unverified, no recovery, secret activity or session change.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/recovery.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/recovery.rs). Start at the pinned review anchor **const DIGITS**, line 22; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 74 source evidence: Pinned source rust/crates/platform/identity/src/recovery.rs (blob 309f0dcef6d4d75f7feaa65508ce998b8d9f0629): Pinned helpers issue and find against recovery-code representations while higher-level durability and protection have separate owners.

Required behavior: Use qualified atomic lifecycle transitions for proof consumption and recovery outcome. Never treat proof helper matching as account or Book write access.

Revision 45 source observation at 2187ba166dcc (blob 309f0dcef6d4d75f7feaa65508ce998b8d9f0629): Recovery code authorizes sign-in in place of a factor proof.

Proposed protected behavior: Consume once with durable receipt; do not convert recovery into elevated Book approval or trusted device enrollment.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/recovery.rs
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

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

## Testing

Proposed acceptance IDs TA06, TA12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.

IA74-01 (NotRun): An account recovery operation is interrupted after the owner consumes its validated proof. Expected: Original scoped operation returns its recorded result or stays unresolved. No second effect or restoration of unrelated access. IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.


---




---

## F1674 · rust/crates/platform/identity/src/recovery.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/recovery.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/recovery.rs.md)

Source Git blob: 309f0dcef6d4d75f7feaa65508ce998b8d9f0629. Companion SHA-256: d6426288033805b4f6d504ff4415945c3eb2d0f649ce919b21852aa95f88480c.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const DIGITS, L22](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/recovery.rs#L22)
- [const COUNT, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/recovery.rs#L26)
- [const ALPHABET, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/recovery.rs#L29)

Local test declarations located: 5; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


#### Revision 74: Identity and permission qualification

Pinned source rust/crates/platform/identity/src/recovery.rs (blob 309f0dcef6d4d75f7feaa65508ce998b8d9f0629): Pinned helpers issue and find against recovery-code representations while higher-level durability and protection have separate owners.

Proposed: Use qualified atomic lifecycle transitions for proof consumption and recovery outcome. Never treat proof helper matching as account or Book write access.

Acceptance: IA74-01 (NotRun): An account recovery operation is interrupted after the owner consumes its validated proof. Expected: Original scoped operation returns its recorded result or stays unresolved. No second effect or restoration of unrelated access. IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.
