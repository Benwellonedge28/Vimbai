# totp.rs

**Contract:** TRUST5-110 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/totp.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Produce qualified step result under approved provider and exact time policy; MFA owns durable scoped consume decision.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

TimeStepUnqualified or AlreadyConsumed emits no factor success.

## Acceptance fixture TRUST5-110-A1

Concurrent same-step fixture yields one admissible consumption after proof validation.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/totp.rs:35](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/totp.rs#L35).

Observed source: Pinned source declares issuer display identity, which is not verified account binding, authentication or session authority.

Required boundary: Authenticator-readiness report stores opaque declared provider/issuer label and separately observed qualification status only. A display label cannot prove possession, verification or session. No secret values, timing, codes or authenticator procedures.

**File-specific proposed acceptance (NotRun):** An inert authenticator descriptor has issuer label and verification-state unknown. Preserve declared label and unresolved authentication; no generation, verification, enrollment or access.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/totp.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/totp.rs). Start at the pinned review anchor **type HmacSha1**, line 20; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/totp.rs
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

## F1679 · rust/crates/platform/identity/src/totp.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/totp.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/totp.rs.md)

Source Git blob: 87b073c7a403e47b9a1e65a4c59b7510ebb21a43. Companion SHA-256: 6efce7d4520c21287c06fd110746f8c393498368d7d6314ee6c817a8544ffe53.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [type HmacSha1, L20](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/totp.rs#L20)
- [const DIGITS, L23](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/totp.rs#L23)
- [const STEP_SECONDS, L26](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/totp.rs#L26)

Local test declarations located: 7; not executed by this card.

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: totp.rs — implementation specification

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## totp.rs — implementation specification

Source blob `87b073c7a403e47b9a1e65a4c59b7510ebb21a43`.

Pinned commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Proposed D2 specification, target D4; not frozen. Inherits security, resilience, sovereignty and coverage mandates. Owned Rust code forbids unsafe. No central runtime dependency or financial posting authority. All budgets are trusted deployment policy, never request-controlled.

### Ownership and interface
Own RFC 4226/6238 computation and provisioning serialization, not enrollment persistence, session issuance or authorization. Existing `secret`, `encode_base32`, `decode_base32`, `hotp_value`, `step_at`, `code_at`, `verify_at`, `provisioning_uri` are migration surfaces. Proposed `TotpProfile { algorithm: TotpAlgorithm, digits: u32, period_seconds: NonZeroU64, drift_steps: u64 }`, `TotpAlgorithm { Sha1, Sha256, Sha512 }`, `TotpError { InvalidProfile, InvalidSecret, InvalidCode, EntropyUnavailable, BudgetExceeded, ClockUntrusted, Replay, StoreUnavailable }`. `generate_secret(profile: &ValidatedProfile, entropy: &mut dyn EntropySource) -> Result<SecretBytes, TotpError>`; `matching_steps(secret: &SecretBytes, code: &str, now_seconds: u64, profile: &ValidatedProfile) -> Result<Vec<u64>, TotpError>`. SecretBytes is opaque, redacted, zeroizing; shared entropy and secret types pending crypto authority reconciliation. ValidatedProfile is privately constructed from approved algorithm profiles and checked work budgets.
### Algorithm and invariants
Preserve legacy SHA1/6 digits/30 seconds/20-byte seed as interoperable profile, not a universal business ceiling. New profiles require authenticator compatibility and security review. Generate seed using approved OS entropy; never panic or substitute predictable randomness. Decode imported Base32 only after explicit human-input normalization of whitespace and separators; reject internal padding, invalid lengths, nonzero trailing bits and undersized keys. Canonical provisioning URI percent-encodes every untrusted field, including secret if not already canonical; never logs or caches URI. Validate ASCII code length; compute counter range with checked arithmetic and bounded candidate count before work. Decode seed once, evaluate all candidates using vetted HMAC and constant-time code comparisons; collect matches without early exit. Reject ambiguous matches rather than allowing replay via another matching counter. MFA store must atomically compare and advance per-enrollment last accepted counter and consume challenge; issue session only after durable success. Reject counters at or below watermark, including after restart. Clock rollback does not reset watermark. Independent offline replicas cannot share one enrollment without coordinated consumption; use device-specific enrollment or deny during partition. Rate limit attempts by account and trust domain; no secret or code in audit. Provisioning requires authenticated re-enrollment and confirmation; revoke old seed atomically after confirmation.
### Recovery and migration
Keep existing enrolled profiles and seed interpretation only through validated migration; quarantine malformed seeds, offer authenticated recovery. Do not silently weaken MFA when entropy, storage or clock unavailable. Preserve encrypted replay watermark in backups; restore with revocation/re-enrollment if rollback cannot be ruled out. Existing mfa.rs callers must be audited before replacing legacy functions.
### Acceptance tests
1. RFC 6238 SHA1 vectors match existing tests; new profiles pass their own published vectors.
2. Inject entropy failure: typed error, no enrollment or session.
3. Invalid Base32 padding and trailing bits rejected; valid human formatting canonicalizes.
4. Drift beyond configured budget rejected before HMAC work.
5. Concurrent reuse of one code yields at most one durable success.
6. Restart and clock rollback cannot reuse consumed counter.
7. Ambiguous counter matches fail closed.
8. Provisioning URI escapes reserved characters and is absent from logs.
9. Partitioned replica cannot independently consume shared enrollment.
10. Existing valid SHA1 enrollment continues after migration.
### D4 blockers
Inspect mfa.rs, session/store transaction interfaces, clock trust and secret storage; approve algorithm registry and exact shared types. Tests specified, not executed.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It was written against commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/src/totp.rs.md`. This compatibility pointer defines no requirements.
