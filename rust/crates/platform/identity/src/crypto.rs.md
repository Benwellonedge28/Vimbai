# crypto.rs design contract

**Contract:** TRUST7-129 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/crypto.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Use scoped qualified provider and algorithm profiles; verification fact cannot imply permission.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

IdentityCryptoProofUnqualified emits no successful identity proof. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-129-A1

Valid synthetic proof qualifies under approved purpose, wrong-scope key refuses. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/crypto.rs:9](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/crypto.rs#L9).

Observed source: Pinned source declares a compatibility digest-returning helper. Type declaration does not prove authenticity, coverage or authorization.

Required boundary: Integrity-reference report retains original input-kind reference and separately supplied verification/coverage status; a digest label is not identity or permission. Preserve legacy helper interface without new crypto methods.

**File-specific proposed acceptance (NotRun):** Two inert evidence descriptors share display digest label but distinct original-reference editions and missing qualification for one. Keep unverified/unknown status, no actual hashing or credential handling.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/crypto.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/crypto.rs). Start at the pinned review anchor **fn sha256_hex**, line 9; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/crypto.rs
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

## F1662 · rust/crates/platform/identity/src/crypto.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/crypto.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/crypto.rs.md)

Source Git blob: 71655b782e0dca830abf9aecd9c9e77e646948f6. Companion SHA-256: 53e6869ecd3c4e4b3c9cac521b0e494735e8cc03d3888a6eeaf65006ca46fa6e.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [fn sha256_hex, L9](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/crypto.rs#L9)
- [fn base64url_decode, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/crypto.rs#L15)
- [fn sextet, L16](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/crypto.rs#L16)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: crypto.rs — implementation specification

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## crypto.rs — implementation specification

Source blob `71655b782e0dca830abf9aecd9c9e77e646948f6`.

### Authority and integration
Pinned commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Proposed contract; D2 candidate, target D4. Inherits security, resilience, sovereignty and coverage mandates. No network, global mutable state or central service dependency. Safe Rust, forbid unsafe in owned code. Operational budgets are deployment policy, not business ceilings. No financial posting authority.

### Ownership and API
Own canonical binary encoding for identity protocols; delegate hashing to `vimbai_common::hash` pending common implementation audit. Do not implement signing, entropy or key storage here. Retain `sha256_hex(&str)->String` for compatibility only; it is not a password KDF or random token generator.
Proposed `decode_jose(input: &str, budget: &DecodeBudget) -> Result<Vec<u8>, DecodeError>`; `DecodeBudget { max_input_bytes: usize, max_output_bytes: usize }`; errors `InvalidAlphabet`, `InvalidLength`, `NonCanonical`, `BudgetExceeded`, `AllocationFailed`. `encode_jose(input: &[u8], budget: &DecodeBudget) -> Result<String, DecodeError>`. Budget supplied by trusted caller. No partial output on failure.
### Algorithm
Reject input above budget before allocating. Accept ASCII A-Z a-z 0-9 hyphen underscore only; reject padding, whitespace, standard base64 symbols. Reject length modulo four equal to one. Compute decoded length using checked arithmetic, reserve fallibly, decode with existing base64 dependency URL_SAFE_NO_PAD configured to reject trailing bits. Verify canonical round trip. Encoding checks output length before allocation. Never normalize signed token bytes before signature verification. Legacy decoder may remain for explicitly identified non-JOSE data only; audit consumers before removal. No fallback from strict verification to permissive parsing.
### Security and recovery
Treat token segments as sensitive; no raw bytes in diagnostics. Invalid input is a typed rejection; exhausted resources are retryable only under authorized budget policy. No entropy fallback; randomness belongs to platform credential issuer. No cache shared across trust domains. Hash identifiers must be purpose-separated by callers; review token derivation before claiming unpredictability.
### Acceptance
1. Empty encoding round trips; protocol layer rejects empty required segments.
2. `Zg` decodes to byte 0x66; `Zh` rejected for nonzero trailing bits.
3. `Zg=`, `+w`, `/w`, whitespace and one-character inputs rejected.
4. Unicode input rejected without panic.
5. Budget exceeded returns typed error without partial output.
6. Arbitrary bytes round trip under budget; fuzz malformed input.
7. SHA-256 known-answer tests match common authority.
8. Signature verification consumes original compact bytes, not re-encoded input (integration test).
### D4 blockers
Audit jose, accounts, common hash, dependency versions and all decoder consumers; confirm shared resource/error types and applicable instructions. No tests executed.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It was written against commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/src/crypto.rs.md`. This compatibility pointer defines no requirements.
