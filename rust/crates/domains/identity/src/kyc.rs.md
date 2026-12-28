# kyc.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A yearly income is kept and answered as text with every digit. One that cannot be read is refused; one nobody gave is null.

**Contract:** TRUST5-036 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/src/kyc.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve original submitted provenance and separate unknown, exact zero, valid precision and malformed values. Admit target precision conversion only through explicit qualified mapping and reviewer evidence.

## Boundary

Economic identity and evidence do not confer credentials, membership or posting authority.

## Failure

KycEvidenceUnqualified cannot satisfy required verification or change regulatory disposition.

## Acceptance fixture TRUST5-036-A1

Test exact zero and malformed income as separate records; neither changes qualification meaning implicitly against compatibility baseline.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


---

## Candidate 106: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/domains/identity/src/kyc.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/identity/src/kyc.rs). Start at the pinned review anchor **const PROFILE**, line 21; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/domains/identity/src/kyc.rs:128` (`pub fn get_profile(`): Financial identity module has a distinct profile retrieval boundary apart from verification handling.

Revision 74 source evidence: Pinned source rust/crates/domains/identity/src/kyc.rs (blob baf1270395b7a8a411d28ab4ec6f459430f22009): The compiled KYC service handles legacy profile commands and simple verification state. The master explicitly identifies the old verification-status basis as historical evidence only.

Required behavior: Preserve display-era status but require independently sourced proof and compatible scope for stronger qualified assurance; don't invent lost monetary precision.

Revision 45 source observation at 2187ba166dcc (blob baf1270395b7a8a411d28ab4ec6f459430f22009): KYC is a domain module, not the platform authentication session store.

Proposed protected behavior: Preserve document evidence and restricted review state; downstream clearance decision independent from login or grant.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: A permitted synthetic profile view preserves original profile identifier and edition independently of supplied review status; retrieval cannot be equated to verified identity or login authority.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/domains/identity/src/kyc.rs
   ↓
protected caller, owner, or authorized reader
```

# Scalability

No semantic limit is imposed on the number of scoped policy records or eligible Books by this design. Existing limits remain visible compatibility behavior; meter scope or secret material explicitly and report a capacity or incomplete outcome.

# Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

# Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

# Errors

Deny or hold stale, unavailable or ambiguous authority; report an authorized reason without leaking other scopes.

# Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

# Testing

File-specific proposed acceptance (NotRun): Synthetic profile reference P is retrieved as a metadata record, and supplied verification outcome absent; view remains recorded-only with verification unknown.

Proposed acceptance IDs TA11, TA12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.

IA74-05 (NotRun): A profile marked verified by legacy document threshold is migrated without primary verification evidence. Expected: Retain historical status and source but don't upgrade assurance. Missing evidence remains explicit. IA74-15 (NotRun): Migration keeps identity/assignment counts but swaps an issuer/subject, Book, or role endpoint. Expected: Block qualification by exact link and authority checks and retain original records readably.


---

[Original pinned companion retained verbatim above.]

---

# F1027 · rust/crates/domains/identity/src/kyc.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/identity/src/kyc.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/identity/src/kyc.rs.md)

Source Git blob: baf1270395b7a8a411d28ab4ec6f459430f22009. Companion SHA-256: 0b32eb374a175bdfdcc4dccf6970aba6684b99b910e0eddc406e3069a0ff1fab.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/identity/Cargo.toml): vimbai_service_identity. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [const PROFILE, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/identity/src/kyc.rs#L21)
- [const DOCUMENTS_TO_VERIFY, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/identity/src/kyc.rs#L24)
- [const RISK_VERIFIED, L27](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/identity/src/kyc.rs#L27)

Local test declarations located: 5; not executed by this card.

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../../platform/books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.


### Revision 74: Identity and permission qualification

Pinned source rust/crates/domains/identity/src/kyc.rs (blob baf1270395b7a8a411d28ab4ec6f459430f22009): The compiled KYC service handles legacy profile commands and simple verification state. The master explicitly identifies the old verification-status basis as historical evidence only.

Proposed: Preserve display-era status but require independently sourced proof and compatible scope for stronger qualified assurance; don't invent lost monetary precision.

Acceptance: IA74-05 (NotRun): A profile marked verified by legacy document threshold is migrated without primary verification evidence. Expected: Retain historical status and source but don't upgrade assurance. Missing evidence remains explicit. IA74-15 (NotRun): Migration keeps identity/assignment counts but swaps an issuer/subject, Book, or role endpoint. Expected: Block qualification by exact link and authority checks and retain original records readably.
