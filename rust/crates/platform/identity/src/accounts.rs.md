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

 
# Ownership

Batch143 master-ownership clarification for **existing** flat module root `rust/crates/platform/identity/src/accounts.rs`; source SHA-256 4320dc334a81445eec13ad47e9d52c7ae52de9c72af1fb1a85dba8e4d2d4d8d1, existing companion predecessor SHA-256 a4064441c2307f9ea922ed0c92875cb6becd50d3206ba52eef7c50506822c4b5. The pinned PLATFORM-IDENTITY-DESIGN.md lines 331–335 expressly retain accounts.rs as the module root declaring nested modules, prohibit competing accounts/mod.rs, and apply same rule to claims.rs and recovery.rs. This owner-local companion remains the flat root contract; child documentary placements are planned without modifying Rust.

Direct nested design references verified in composed preview:

- [accounts/account.rs.md](accounts/account.rs.md)
- [accounts/account_profile.rs.md](accounts/account_profile.rs.md)
- [accounts/account_reference.rs.md](accounts/account_reference.rs.md)
- [accounts/account_registry.rs.md](accounts/account_registry.rs.md)
- [accounts/account_revision.rs.md](accounts/account_revision.rs.md)
- [accounts/account_status.rs.md](accounts/account_status.rs.md)
- [accounts/identifiers/mod.rs.md](accounts/identifiers/mod.rs.md)
- [accounts/management/mod.rs.md](accounts/management/mod.rs.md)
- [accounts/queries/mod.rs.md](accounts/queries/mod.rs.md)
- [accounts/registration/mod.rs.md](accounts/registration/mod.rs.md)

# Does not own

No competing root mod.rs, runtime declarations, credential values, verification procedures, actual authorization or operational identity effect. Existing compatibility and all old design bytes remain unchanged.

# Invariants

Flat source root retained; nested companions are documentary. Synthetic account update refers to superseded account identity while a historical session cites original record. Do not overwrite historical identity; new revision requires owner outcome and no membership or authority inferred. Authority, result receipts and historical record identities remain distinct.

# Integration

```text
existing accounts.rs flat root and original record evidence
    ↓
planned nested documentary contracts
    ↓
Platform Identity owner/evidence consumers
```

# Scalability

No semantic limit is imposed on legitimate record references for operational account identity, contact-channel record references, registration and lifecycle separation. Read bounded references with explicit incomplete coverage.

# Determinism

Preserve original source identities, versions, recorded source position and result evidence; migration does not reinterpret historical records or upgrade authority.

# Resource safety

Safe Rust when implemented, synthetic opaque references only; no actual credential operations, private source values or live processing.

# Errors

Unknown or contradictory references remain explicit; missing child coverage does not establish migration completed, authentication qualified or restored account.

# Serialization

Use approved existing typed metadata primitives, not new active formats. Preserve source record IDs, revisions, status and opaque evidence citations.

# Testing

Proposed EXT143-FLAT-accounts (NotRun). Fixture: existing accounts.rs is retained byte-identical, all canonical children documented, no competing accounts/mod.rs. Expected: the exact module-root ownership remains consistent with master and prior contracts; actual source/module compilation and feature testing remain NotRun. Synthetic account update refers to superseded account identity while a historical session cites original record. Do not overwrite historical identity; new revision requires owner outcome and no membership or authority inferred.

---

## Reconciled contract: accounts.rs implementation contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## accounts.rs implementation contract
Source: rust/crates/platform/identity/src/accounts.rs; blob bbe48512ca0bedd68a525eb2926fd070c80cd8b1.
Evidence: Partial source inspection: first 12,000 of 37,544 characters. Remaining implementation and tests not inspected.

Status: D2 candidate; target D4. Pinned commit 0801fdb6807c99f985a6a8ace878cf9de42345c6. Proposed interfaces, not existing APIs. Safe Rust; no arbitrary business ceilings. Operational budgets are validated deployment policy. Identity authority is deployment-scoped; Book access is separately authorized. Database transaction capability and consumers must be verified before freeze. No secrets in logs, debug, telemetry or public DTOs. Fail closed on unavailable authority; independent deployments remain operational.
### Ownership and interfaces
Account lifecycle, credential binding and principal status belong to identity; permission catalogue and role evaluation belong to RBAC. Preserve legacy 22 capabilities as migration identifiers, not a ceiling. Separate private CredentialRecord from public AccountView; remove general serialization and Debug from secrets. Proposed register(scope, RegistrationIntent, TrustedContext) -> Result<AccountView, AccountFault>; authenticate(scope, LoginIntent, TrustedContext) -> Result<AuthProgress, AccountFault>. AuthProgress is ChallengeRequired or Issued; no bearer in challenge state. Registration cannot grant roles from untrusted input. Personal accounts need no organisation membership or KYC.
### Algorithm and integration
Normalize login identifiers under versioned policy; enforce unique scoped index in transaction. Unknown account and bad password return equivalent public rejection and bounded comparable work. Password verification delegates to password.rs; successful rehash uses compare-and-swap on credential revision. Status and credential revision rechecked at session issuance. Resolve capabilities through canonical RBAC, then ABAC and operation gate; cached token claims are hints, not permanent authority. Account suspension increments authorization epoch and revokes sessions atomically with audit outbox. No automatic external money movement. Migration preserves existing IDs and role mappings; quarantine ambiguous identity collisions and unknown permissions rather than granting them.
### Acceptance
A1 concurrent duplicate registration yields one account. A2 supplied administrator role never grants privilege. A3 personal account works without organisation. A4 inactive principal cannot issue session. A5 MFA-required login issues challenge only. A6 credential fields absent from public serialization. A7 new registered capability can be evaluated without changing fixed list. A8 failed transaction leaves no session or partial account. A9 revocation survives restart. A10 legacy password migration preserves valid credentials.
