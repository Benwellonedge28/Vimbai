# idp.rs design contract

**Contract:** TRUST6-119 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/idp.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve provider configuration under exact scoped organisation and alias; qualified policy and keys from named owner only.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ProviderRegistrationMissing prevents cross-org fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-119-A1

Same alias in separate organisations binds separately; foreign provider cannot issue session. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/idp.rs:15](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/idp.rs#L15).

Observed source: Pinned source declares identity-provider category vocabulary distinct from registration and actual provider qualification.

Required boundary: Provider catalogue report preserves declared kind, opaque provider identity and edition separately from observed qualification/availability state; a provider label cannot imply successful authentication.

**File-specific proposed acceptance (NotRun):** Two fabricated provider entries share display name but distinct registration editions, one verification unavailable. Keep distinct and unqualified without provider contact or sign-in.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/idp.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/idp.rs). Start at the pinned review anchor **enum ProviderKind**, line 15; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/idp.rs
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

## F1668 · rust/crates/platform/identity/src/idp.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/idp.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/idp.rs.md)

Source Git blob: d8f3d45381c30b8c11c9853e6fa5644286cc6ff9. Companion SHA-256: f0a2dc57f8253f67d76890bae704bfb0e796a19122eb48ab264ec64594f3af85.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [enum ProviderKind, L15](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/idp.rs#L15)
- [fn value, L24](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/idp.rs#L24)
- [fn parse, L34](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/idp.rs#L34)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: idp.rs — implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## idp.rs — implementation contract

Status: D2 candidate; target D4. Unclaimed local draft.

Source: `rust/crates/platform/identity/src/idp.rs` at `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `d8f3d45381c30b8c11c9853e6fa5644286cc6ff9`. Full source inspected. Authority: root design, identity and zero-trust contracts, coverage readiness gates. Safe Rust 2021; no arbitrary business ceilings.

### Ownership and interface
Own provider configuration and lifecycle, not authentication or role grants. Replace concatenated registry key with structured `(OrganizationId, ProviderAlias)` within deployment scope. Proposed `ProviderRegistration`, `ProviderRevision(u64)`, `ProviderState { Draft, Validated, Active, Disabled, Retired }`, and `ProviderSnapshot` with private fields. `register(expected_revision, candidate, admin_evidence)`, `activate(expected_revision, validation_evidence)`, `disable(expected_revision, reason)`, `snapshot(scope, alias)` return typed results. Canonical IDs, evidence and persistence interfaces pending store audit.
### Lifecycle and algorithms
Draft -> Validated -> Active -> Disabled -> Retired; disabled may return to validated after fresh evidence. Every mutation checks scoped admin permission and expected revision, validates full configuration, commits audit and state atomically. Concurrent update loses with conflict, never overwrites. Rotation stages new keys, validates algorithm/key use, publishes a new immutable revision, and expires old keys according to explicit overlap and revocation rules. Emergency revocation takes precedence over overlap. Authentication binds provider revision and rechecks active state at session issuance. No mutable public reference may bypass validation.
Single issuer and audience authority: derive ClaimsPolicy from registration; reject conflicting duplicated fields. Explicit email verification policy, nonce policy and role mapping; no vendor name grants trust. Provider kind extensible through registered protocol adapters, unknown kinds disabled. Jurisdiction and locale come from explicit local configuration, not inferred from provider brand or IP. No universal country default. Secrets held by opaque references, never in Debug or public advertised output.
### Integration, resilience and migration
Reuse existing IdpRegistry as compatibility read view; migrate legacy keys from actual stored organisation and alias fields, quarantine collisions or conflicting policy fields. Existing enabled records require validation before activation. Persist revision and revocation state locally; independent organisations must not share mutable registry state. Offline configuration imports require local authorization and integrity evidence. Paginated admin listing with stable ordering; bounded per-tenant work. Failure of a provider must not disable unrelated local authentication. Do not bypass MFA or authorization for recovery.
### Acceptance tests
- Distinct tuple keys containing delimiters cannot collide.
- Unauthorized and cross-organisation mutations fail without state changes.
- Concurrent updates with same revision yield exactly one commit.
- Conflicting issuer/audience configuration rejected.
- Disabled or revoked provider cannot issue a new session, including racing verification.
- Key rotation retains only explicitly authorized overlap; emergency revoke denies immediately within local authority.
- No implicit jurisdiction or verified-email assumption.
- Advertised output and diagnostics contain no secrets.
- Crash between state and audit cannot expose partial activation.

### D4 gate
Resolve nested instructions, exact shared types, storage transactions, all consumers and dependency approval; reconcile tests and migration before declaring D4. No runtime tests executed.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/src/idp.rs.md`. This compatibility pointer defines no requirements.
