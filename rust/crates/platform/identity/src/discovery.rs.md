# discovery.rs design contract

**Contract:** TRUST6-118 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/discovery.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Treat discovery as scoped unverified metadata until configured issuer/provider validation succeeds.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DiscoveryBindingUnqualified cannot auto-enroll issuer. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST6-118-A1

Change issuer while alias unchanged: no new trusted session evidence. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


---

## Candidate 100: source-anchored implementation readiness

# Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/discovery.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/discovery.rs). Start at the pinned review anchor **struct DiscoveryDocument**, line 12; an anchor is not a verified runtime effect.

# Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

# Invariants

Observed pinned source `rust/crates/platform/identity/src/discovery.rs:12` (`struct DiscoveryDocument {`): Provider discovery data has a separate document type declaration in the platform identity module.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

Reconciliation rule: Public provider metadata is retained as a versioned catalog artifact and does not establish account identity or permission merely by availability.

# Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/discovery.rs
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

Persist only required policy/actor references; do not encode raw credentials or infer scope from labels.

# Testing

File-specific proposed acceptance (NotRun): Synthetic provider metadata document P is present but a supplied account access decision is deny; report metadata available and independent denial.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---

[Original pinned companion retained verbatim above.]

---

# F1663 · rust/crates/platform/identity/src/discovery.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/discovery.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/discovery.rs.md)

Source Git blob: c5ca16e9a17d22bf96dfbce4b67aec3ac635c875. Companion SHA-256: 341ed43a236ce64295c2b95152c65a575e5915f753c95403bc8f527fde6d2800.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

### Review anchors

- [struct DiscoveryDocument, L12](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/discovery.rs#L12)
- [fn from_json, L35](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/discovery.rs#L35)
- [fn validate, L48](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/discovery.rs#L48)

### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: discovery.rs — implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## discovery.rs — implementation contract

Status: D2 candidate; target D4. Unclaimed local draft.

Source: `rust/crates/platform/identity/src/discovery.rs` at `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `c5ca16e9a17d22bf96dfbce4b67aec3ac635c875`. Full source inspected. Authority: root design, identity and zero-trust contracts, coverage readiness gates. Safe Rust 2021; no arbitrary business ceilings.

### Ownership and interface
Own parsing and validation of discovery metadata; no HTTP, DNS, trust registration or key fetching. Preserve `DiscoveryDocument::from_json` and `validate` as compatibility adapters. Proposed `validate_registered(raw: &[u8], registration: &ProviderRegistration, budget: &DiscoveryBudget) -> Result<ValidatedDiscovery, SsoError>` returns an opaque snapshot containing issuer, typed endpoints, permitted algorithm intersection, registration revision and document digest. Registration and budget types are provisional until idp/store consumers are reconciled.
### Algorithm and invariants
1. Check byte budget before allocation; parse one JSON object with duplicate security-field rejection, typed arrays and bounded nesting. Reject missing issuer, empty required endpoints and invalid types.
2. Compare issuer byte-for-byte with registered issuer; no trailing slash normalization. Parse URLs structurally; require HTTPS, host, valid port, no userinfo or fragment. Apply registered endpoint origin allowlist, including explicitly approved cross-origin endpoints. Do not infer trust from DNS or TLS alone.
3. Require nonempty intersection of offered and locally approved algorithms for OIDC profile; absent metadata is rejected unless a separately approved static-key profile applies. Discovery never expands algorithm authority.
4. Return immutable validated snapshot; caller fetches keys only via approved egress adapter. Adapter validates every redirect and resolved address, blocks unauthorized internal/metadata destinations, supports explicitly registered private IdPs, and enforces response and time budgets. No automatic token-supplied URL fetching.
### Failure, resilience and migration
Retain last-known-good metadata only within configured freshness and revocation policy. Failed refresh never replaces it or extends expiry. Offline deployments may import authenticated metadata snapshots under local authority. Cache by deployment, organisation, provider and revision; isolate refresh queues. Preserve legacy JSON shape for read-only display, never use unvalidated fields for authentication. Existing issuer normalization requires explicit re-registration rather than silent aliasing.
### Acceptance tests
- Reject duplicate issuer, malformed JSON, wrong field types and oversized/deep input without panic.
- Reject issuer differing only by trailing slash.
- Reject malformed HTTPS URL, userinfo and unapproved origin.
- Egress adapter refuses unapproved redirects and address changes; approved private IdP remains usable.
- No algorithm intersection or absent mandatory algorithm metadata denies activation.
- Refresh failure preserves old digest and expiry; expired snapshot cannot authenticate.
- Identical metadata and registration produce identical validation outcome.
- Two organisations using same issuer cannot share unscoped cache entries.

### D4 gate
Resolve nested instructions, exact shared types, storage transactions, all consumers and dependency approval; reconcile tests and migration before declaring D4. No runtime tests executed.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/src/discovery.rs.md`. This compatibility pointer defines no requirements.
