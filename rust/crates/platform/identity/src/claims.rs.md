# claims.rs

**Contract:** TRUST5-104 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/src/claims.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Validate mandatory typed issuer, audience, subject and time claims from verified tokens before mapping to principal scope.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

RequiredClaimInvalid denies duplicates and wrong types.

## Acceptance fixture TRUST5-104-A1

Duplicate required claim creates no local session.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Batch 105 readiness rider: Map federation by issuer and subject

[Review scope](../../../../../review/BATCH-105-MIGRATION-ACTIVATION-PACKET.md). Existing design and scoped repository observations reconciled in this migration and activation packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `c0f58670583816fc347bc4f043481436e6b6b823`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Identity owns approved mapping independent from transport input.

**Typed input and preconditions:** ProviderId, verified issuer/audience/subject, ClaimsPolicyRevision, BookScope at authorization stage..

**Required result:** Use one stable principal from provider-qualified mapping, then independently resolve supported authority.

**Failure/no-effect boundary:** No email-only merge, stale policy or unverified assertions qualify.

**Acceptance cases (NotRun):**

- B105-19-A: Verified same issuer and subject requalify canonical principal under unchanged mapping.
- B105-19-B: Same email from a different provider remains distinct or unresolved.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/src/claims.rs:13](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/src/claims.rs#L13).

Observed source: Pinned source declares claim-mapping policy representation separately from verification and Identity mapping outcome.

Required boundary: Claim-evidence summary retains opaque issuer/subject reference and mapping-policy edition separately from independently reported verified identity and current scope status. Missing mapping is unresolved, not local account/session permission.

**File-specific proposed acceptance (NotRun):** Two fabricated claim descriptors share subject display label but issuer references differ; one mapping outcome absent. Keep separate and unresolved without inspecting credentials, mapping real identities or granting access. Historical TA11 and TA12 remain NotRun.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns the declarations and behavior scoped to this module in [`rust/crates/platform/identity/src/claims.rs`](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/claims.rs). Start at the pinned review anchor **struct ClaimsPolicy**, line 13; an anchor is not a verified runtime effect.

## Does not own

This file does not own adjacent capabilities or a sibling crate’s authority. Use Safe Rust for implementation and native concurrency at the declared boundary.

## Invariants

Revision 45 source observation at 2187ba166dcc (blob c0f58670583816fc347bc4f043481436e6b6b823): Module separates claims verification and mapping.

Proposed protected behavior: Bind verified issuer/subject to stable principal and purpose; unmapped input does not receive default account privileges.

Keep actor, Book, tenant and effect binding exact; current read permission is separate from historical commit. File-specific preservation: Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

## Integration

```text
scope and policy evidence
   ↓
rust/crates/platform/identity/src/claims.rs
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

Proposed acceptance IDs TA11, TA12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Exercise current permit, stale or revoked scope, and a denial with no unauthorized output. New or proposed checks are NotRun unless qualifying results are identified below.


---




---

## F1660 · rust/crates/platform/identity/src/claims.rs

[Pinned source](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/claims.rs) · [Owning companion](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/claims.rs.md)

Source Git blob: c0f58670583816fc347bc4f043481436e6b6b823. Companion SHA-256: 7066fcf38a3a049bf98b2e2da69cc7980de77b921e714c692bb0bdae9c1763cd.

[Build context](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/Cargo.toml): vimbai_sso. Review type: source module. Static source verified; runtime NotRun.

#### Review anchors

- [struct ClaimsPolicy, L13](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/claims.rs#L13)
- [struct Identity, L31](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/claims.rs#L31)
- [fn string_claim, L43](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/platform/identity/src/claims.rs#L43)

#### Implementation boundary

**Preserve:** Preserve scoped authority, verified evidence and current disclosure decisions independently of history.

**Scope and protection:** Prove distinct ownership and current membership on independent and associated Books. One profile label must not change either permission or protected acceptance.

**Evidence required:** Check the qualified same-scope path, missing/expired authority refusal and forbidden cross-scope disclosure. Keep decision, execution and recorded evidence separate. No new fallback from absence.

[Shared Books contract](../../books/BOOKS-DESIGN.md) · [Verification and blocker rule](../../../../../.github/workflows/WORKFLOWS-DESIGN.md). Do not replace the repository companion with this card.

 
# Ownership

Batch143 master-ownership clarification for **existing** flat module root `rust/crates/platform/identity/src/claims.rs`; source SHA-256 92e0cdae5cf19965d3cc792c3052930d1628f4f47fdd1272395acf1dd19b98fb, existing companion predecessor SHA-256 37f0339704ad0276baf1e050664993f4d9cc6d41a1158f88b4f16c6f865420ce. The pinned PLATFORM-IDENTITY-DESIGN.md lines 331–335 expressly retain accounts.rs as the module root declaring nested modules, prohibit competing accounts/mod.rs, and apply same rule to claims.rs and recovery.rs. This owner-local companion remains the flat root contract; child documentary placements are planned without modifying Rust.

Direct nested design references verified in composed preview:

- [claims/claim.rs.md](claims/claim.rs.md)
- [claims/claim_mapping.rs.md](claims/claim_mapping.rs.md)
- [claims/claim_provenance.rs.md](claims/claim_provenance.rs.md)
- [claims/claim_registry.rs.md](claims/claim_registry.rs.md)
- [claims/claim_source.rs.md](claims/claim_source.rs.md)
- [claims/claim_type.rs.md](claims/claim_type.rs.md)
- [claims/claim_validity.rs.md](claims/claim_validity.rs.md)
- [claims/external/mod.rs.md](claims/external/mod.rs.md)
- [claims/standard/mod.rs.md](claims/standard/mod.rs.md)
- [claims/validation/mod.rs.md](claims/validation/mod.rs.md)

# Does not own

No competing root mod.rs, runtime declarations, credential values, verification procedures, actual authorization or operational identity effect. Existing compatibility and all old design bytes remain unchanged.

# Invariants

Flat source root retained; nested companions are documentary. Synthetic two external issuers supply same group/subject display label. Preserve issuer-scoped distinct claim references; no local role or account equivalence inferred. Authority, result receipts and historical record identities remain distinct.

# Integration

```text
existing claims.rs flat root and original record evidence
    ↓
planned nested documentary contracts
    ↓
Platform Identity owner/evidence consumers
```

# Scalability

No semantic limit is imposed on legitimate record references for issuer-scoped identity claim metadata and explicitly separate validation/authority outcomes. Read bounded references with explicit incomplete coverage.

# Determinism

Preserve original source identities, versions, recorded source position and result evidence; migration does not reinterpret historical records or upgrade authority.

# Resource safety

Safe Rust when implemented, synthetic opaque references only; no actual credential operations, private source values or live processing.

# Errors

Unknown or contradictory references remain explicit; missing child coverage does not establish migration completed, authentication qualified or restored account.

# Serialization

Use approved existing typed metadata primitives, not new active formats. Preserve source record IDs, revisions, status and opaque evidence citations.

# Testing

Proposed EXT143-FLAT-claims (NotRun). Fixture: existing claims.rs is retained byte-identical, all canonical children documented, no competing claims/mod.rs. Expected: the exact module-root ownership remains consistent with master and prior contracts; actual source/module compilation and feature testing remain NotRun. Synthetic two external issuers supply same group/subject display label. Preserve issuer-scoped distinct claim references; no local role or account equivalence inferred.

---

## Reconciled contract: claims.rs — implementation specification

> Merged unchanged from the former design overlay. The source it describes has not changed since. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## claims.rs — implementation specification

Source blob `c0f58670583816fc347bc4f043481436e6b6b823`.

Pinned commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Proposed D2 specification, target D4; not frozen. Inherits security, resilience, sovereignty and coverage mandates. Owned Rust code forbids unsafe. No central runtime dependency or financial posting authority. All budgets are trusted deployment policy, never request-controlled.

### Ownership and interface
Own semantic validation of cryptographically verified claims and mapping to local principal candidates. Do not own RBAC grants, KYC, session issuance or key retrieval. Existing ClaimsPolicy and Identity are compatibility projections, not proof. Proposed `map_verified(token: VerifiedJwt, policy: &ValidatedClaimsPolicy, context: &LoginContext) -> Result<VerifiedIdentity, SsoError>`; `ExternalSubject { provider_id: ProviderId, issuer: String, subject: String }`; opaque VerifiedIdentity binds local principal, organisation, provider revision, authentication evidence and expiry. LoginContext carries trusted time, intended client, nonce challenge and trust scope. Canonical IDs and session transaction interface pending audit. Remove public `map_claims(&ParsedJwt, ...)` from enforcement path; never accept caller-constructed Identity as proof.
### Validation algorithm
Validate policy before activation: nonempty exact issuer/client identifiers, nonnegative bounded leeway, token age/lifetime policy, explicit role mappings. Require exact issuer equality (no trailing slash normalization); nonempty subject and correctly typed audience list. Require intended client audience and authorized-party validation for multi-audience ID tokens. Require exp and iat for OIDC ID token profile; optional nbf must be valid when present. Parse NumericDate as exact integral seconds under this profile; reject strings, fractional values and out-of-range numbers, not silently treat malformed optional claims as absent. Convert to microseconds using checked arithmetic; reject at now >= exp + leeway; reject nbf or iat beyond now + leeway; enforce maximum age and lifetime, exp after iat. Require nonce for initiated login, bind to provider/client/organisation and consume atomically with session issuance; no replay on concurrent requests. Validate token purpose to prevent access-token substitution. External identity key is provider/issuer/subject, not email; no automatic account linking by email. Require boolean email_verified where configured; normalize and validate domains using approved policy; never treat email verification as financial identity verification. Map only explicitly configured group and direct-role claims to local role identifiers scoped to organisation; unknown roles ignored and audited, never promoted. Reject malformed security claims; optional display attributes may be discarded with diagnostic. Locale and timezone are presentation hints, never jurisdiction authority. Return candidate identity only after all checks; local account status, revocation and RBAC/ABAC still required before execution.
### Recovery and migration
Use local provider policy and cached valid trust evidence for supported offline authentication; external login unavailable when required evidence cannot be obtained. Local authentication remains independent. Migrate existing issuer aliases through explicit administrator-approved provider mapping, not implicit normalization. Detect subject collisions before linking; quarantine ambiguous accounts. Preserve old role mapping evidence and require explicit approval of previously unmapped direct roles. Do not log raw claims, email or nonce. Audit stable codes and protected correlation identifiers.
### Acceptance tests
1. Unsigned parsed token cannot reach verified mapping API.
2. Issuer differing only by trailing slash rejected unless separately configured provider.
3. Wrong audience or authorized party rejected.
4. Exact expiration boundary rejects; checked overflow returns error.
5. Malformed optional nbf/iat cannot bypass checks.
6. Concurrent nonce reuse yields at most one session.
7. Same subject from distinct issuers does not merge accounts.
8. Unmapped external admin role grants nothing.
9. String email_verified rejected in strict profile.
10. Locale/timezone cannot change accounting jurisdiction or authorization.
### D4 blockers
Inspect session.rs, store.rs, idp.rs, accounts.rs, canonical identity types and runtime middleware. Reconcile nonce transaction, time/error types and all public callers. Tests not executed.

---

## Reconciled contract: Relocated specification

> Merged unchanged from the former design overlay. It was written against commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, so check its statements about existing behaviour against the current code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## Relocated specification

Canonical authority: `rust/crates/platform/identity/src/claims.rs.md`. This compatibility pointer defines no requirements.
