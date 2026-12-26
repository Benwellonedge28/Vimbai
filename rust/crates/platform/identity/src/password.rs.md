# password.rs design contract

**Contract:** TRUST7-133 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/password.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Verify configured credential format and protect unapproved hash migration; rehash only from qualified success and storage admission.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PasswordFormatUnsupported cannot authenticate. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-133-A1

Approved synthetic legacy credential may request rehash; unknown format and wrong password never do. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/password.rs:36](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/password.rs#L36).

Observed source: Pinned password module declares a typed fault vocabulary. Static fault categories do not establish accepted credential or authentication state.

Required boundary: Credential-validation diagnostic metadata records generic safe fault category and observed fixture/run status separately; never include raw input, derived material or procedural password treatment. Fault or success label alone is not current session authorization.

**File-specific proposed acceptance (NotRun):** Two fabricated diagnostic records denote unsupported versus unavailable validation outcome. Preserve distinct categories, neither produces an authentication or session; no password or secret handling.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/password.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/password.rs). Start at the pinned review anchor **const MIN_CHARACTERS**, line 25; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/password.rs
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

## F1672 · rust/crates/platform/identity/src/password.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/password.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/password.rs.md)

Source Git blob: 1e5950053d5bb80a727d471fb4922a3591364a07. Companion SHA-256: 81eb886446ba4389825c02aef420fe5159abe94812bb7e7893cbbcfe68decb46.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [const MIN_CHARACTERS, L25](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/password.rs#L25)
- [const MAX_BYTES, L29](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/password.rs#L29)
- [const COST, L32](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/password.rs#L32)

Local test declarations located: 11; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: password.rs — implementation specification

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## password.rs — implementation specification

Source blob `1e5950053d5bb80a727d471fb4922a3591364a07`.

### Authority and integration
Pinned commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Proposed contract; D2 candidate, target D4. Inherits security, resilience, sovereignty and coverage mandates. No network, global mutable state or central service dependency. Safe Rust, forbid unsafe in owned code. Operational budgets are deployment policy, not business ceilings. No financial posting authority.

### Ownership and proposed interfaces
Own password validation and versioned verifier; caller owns authorization, account persistence, rate limiting and session revocation. `PasswordPolicy { min_chars: usize, max_input_bytes: usize, max_normalized_bytes: usize, algorithm: HashProfile, corpus_revision: String }`; `HashProfile::Argon2id { memory_kib: u32, iterations: u32, lanes: u32 }`; legacy bcrypt verify-only. `CredentialRecord { encoded_hash: String, normalization: NormalizationVersion, revision: u64 }`. `NormalizationVersion` distinguishes raw legacy, NFKC legacy and NFC new. `verify(password: &str, record: &CredentialRecord, policy: &PasswordPolicy, budget: &HashBudget) -> Result<VerifyOutcome, PasswordError>`; outcomes mismatch, matched, matched-needs-upgrade. Errors distinguish malformed record, unsupported algorithm, policy violation, entropy unavailable, resource exhausted, provider failure. Public login response remains generic. Proposed new Argon2id dependency requires review; no custom KDF.
### Algorithms and lifecycle
New credentials: validate input budget before normalization, normalize NFC, check normalized budget and character count, compare whole candidate against local signed/versioned blocklist including context-specific candidates; no composition rules or routine expiry. Proposed minimum 15 characters for password-only, 8 when always used with MFA; permit at least 64 characters within configured byte budget. Use calibrated Argon2id parameters with reviewed security floors and maximum verification resource budget; never lower parameters silently. Generate independent random salt via approved OS entropy adapter; failure aborts. Store PHC encoding and normalization version, never plaintext. Parse and validate encoded parameters before expensive computation. Legacy bcrypt uses 72-byte algorithm boundary, never truncate. For records without normalization metadata preserve existing normalized-first then raw fallback under bounded work; on successful verification upgrade using revision compare-and-swap, preserving original until durable commit. Explicit reset required if legacy semantics cannot be preserved safely. Do not rehash on mismatch. Distinguish hash generation failure from length failure. Caller must enforce per-account and deployment work admission, generic failure and comparable unknown-account work, and revoke sessions on authorized reset. Rehash failure must not silently corrupt old record; report protected diagnostic and retry under policy.
### Resilience and privacy
Offline corpus updates optional and authenticated; unavailable mandatory corpus prevents new password enrollment, not existing verification. No password or hash in logs, audit or network telemetry. Minimize secret copies and use reviewed zeroization where supported; do not promise compiler-wide erasure. Bound concurrent KDF memory per deployment and isolate tenants. Restore credential records with version metadata; revocation state must not regress on restore.
### Acceptance
1. Password-only policy rejects 14 characters, accepts eligible 15; MFA profile tests 8.
2. Eligible 64-character Unicode passphrase accepted under modern profile.
3. Legacy 73-byte input never truncated; old valid bcrypt verifies.
4. NFC equivalent input verifies new record; legacy NFKC compatibility tested separately.
5. Unknown algorithm or excessive stored work parameters rejected before KDF.
6. Entropy failure creates no credential; resource exhaustion distinct internally.
7. Concurrent reset defeats stale rehash CAS; crash leaves valid old or new record.
8. Blocklist revision and offline behavior tested; no plaintext leaves boundary.
9. Wrong password never upgrades record; public errors do not reveal account existence.
10. Fuzz PHC parsing and normalization; load test tenant work isolation.
### D4 blockers
Inspect accounts, recovery, session and persistence; approve Argon2id/zeroization dependencies, entropy interface, parameter calibration and migration schema. No tests executed.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It was written against commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/src/password.rs.md`. This compatibility pointer defines no requirements.
