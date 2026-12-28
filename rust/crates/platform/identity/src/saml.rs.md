# saml.rs design contract

**Contract:** TRUST7-134 · **Owner lane:** Platform Identity · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/saml.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Qualify provider, audience, expired/current assertion boundaries and signature independently of role claim.

## Boundary and compatibility

Identity supplies scoped authentication, assurance or session evidence. Security and access authorities own protected permissions. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

SamlAssertionUnqualified yields no local session. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-134-A1

Wrong-audience synthetic signed fixture cannot issue session. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/saml.rs:21](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/saml.rs#L21).

Observed source: Pinned source declares an assertion representation, distinct from independently verified mapping and session outcome.

Required boundary: Assertion-summary metadata retains opaque assertion/issuer/revision references and separately reported qualification/identity mapping status. Representation alone cannot establish verified authority; keep raw assertion data absent.

**File-specific proposed acceptance (NotRun):** Two fabricated assertion descriptors share display issuer label but have distinct edition references. One result missing; keep unqualified, no parsing, verification, external request or login.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/saml.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/saml.rs). Start at the pinned review anchor **struct SamlAssertion**, line 21; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/saml.rs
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

## F1675 · rust/crates/platform/identity/src/saml.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/saml.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/saml.rs.md)

Source Git blob: b31ca2fe4f088f3238b66109ce44e0bac01a19c8. Companion SHA-256: bae0bfde65dc2910b3381f2a02529662bbbe4ec212d3847e71dad7d61c9078d0.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct SamlAssertion, L21](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/saml.rs#L21)
- [fn attribute, L35](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/saml.rs#L35)
- [fn email, L43](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/saml.rs#L43)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

---

## Reconciled contract: saml.rs — implementation contract

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## saml.rs — implementation contract

Status: D2 candidate; target D4. Unclaimed local draft.

Source: `rust/crates/platform/identity/src/saml.rs` at `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `b31ca2fe4f088f3238b66109ce44e0bac01a19c8`. Full source inspected. Authority: root design, identity and zero-trust contracts, coverage readiness gates. Safe Rust 2021; no arbitrary business ceilings.

### Ownership and interface
Own SAML protocol parsing and verification, not provider registration, session issuance or role assignment. Existing `parse_assertion`, `AssertionPolicy::check`, `verify_signature` are not a sufficient standard SAML authentication boundary. Proposed `verify_response(raw: &[u8], provider: &ProviderSnapshot, request: &PendingLogin, now: TrustedInstant, budget: &SamlBudget) -> Result<VerifiedSamlIdentity, SsoError>`; opaque output binds verified assertion ID, issuer, subject, audience, request ID, recipient, expiry, provider revision and digest. Types provisional pending store/session audit.
### Verification algorithm
1. Enforce input size, depth, node, attribute and signature-work budgets before expensive work. Parse namespace-aware XML, reject DTD/external entities, malformed attributes, duplicate IDs, ambiguous assertion selection and unsupported critical conditions.
2. Require supported SAML 2.0 profile and exact expected element paths. Verify XMLDSig with a reviewed implementation supporting the selected canonicalization, reference and transform algorithms. Resolve references uniquely within document; reject external references, unsupported transforms and unsigned consumed assertions. Never reconstruct signed bytes from a separate parser or trust KeyInfo as a new authority. Use only registered keys. If no reviewed compatible implementation is available, disable standard SAML authentication; detached signatures remain a separately named, explicitly configured legacy profile, never an automatic fallback.
3. Consume claims exclusively from the verified node. Validate exact issuer, nonempty subject, expected audience (each AudienceRestriction must be satisfied), destination, recipient, bearer confirmation and InResponseTo for solicited login. Reject unsolicited login unless explicitly supported by a separately reviewed profile. Require success status and appropriate authentication context.
4. Require valid IssueInstant and expiry; check NotBefore when present; exclusive NotOnOrAfter boundary, checked integer microseconds and validated nonnegative skew. Reject missing required timestamps, future issue time and excessive age. Do not interpret NameID as verified email without explicit provider policy.
5. Map external attributes only through registered mappings. Atomically consume pending request and assertion replay identifier with session issuance, checking provider revision and revocation. No reusable success on failed commit.
### Recovery and compatibility
Retain replay records through acceptance window and skew; restore must not resurrect consumed assertions. Offline verification only with valid local trust snapshot and replay authority; partitions without exclusive replay ownership deny session issuance. Per-provider budgets isolate expensive XML verification. Public errors use stable codes, no XML or personal claims. Existing detached verification tests remain compatibility tests, not proof of XMLDSig conformance. Migration requires signed fixtures from supported IdPs and explicit profile selection.
### Acceptance tests
- Reject wrong namespace, duplicate IDs, multiple ambiguous assertions and malformed XML.
- Reject unsigned assertion even if another node has a valid signature.
- Reject unsupported transforms, external references and unregistered keys.
- Valid signed fixture maps only the verified assertion.
- Reject missing/invalid expiry, future issue time and exact expiry boundary.
- Multiple audience restrictions must each match.
- Reject mismatched recipient, destination or request ID.
- Concurrent replay attempts issue at most one session; crash recovery preserves consumption.
- Unmapped roles and unverified email do not grant privileges.
- Oversized XML and exhausted crypto budget fail safely without affecting another organisation.

### D4 gate
Resolve nested instructions, exact shared types, storage transactions, all consumers and dependency approval; reconcile tests and migration before declaring D4. No runtime tests executed.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It names no source revision, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/src/saml.rs.md`. This compatibility pointer defines no requirements.
