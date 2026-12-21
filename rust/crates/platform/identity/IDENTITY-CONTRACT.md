# IDENTITY CONTRACT

**Contract:** TRUST5-089 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned master inventory line 251](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/identity/PLATFORM-IDENTITY-DESIGN.md#L251).

Draft based on a master-named path. Status and failure labels describe proposed behavior and are not existing API or wire variants.

## Behavior

Issue scoped versioned principal, factor, assurance and session evidence. Security/Access Control decide effects; Domain Identity owns economic verification.

## Boundary

Authentication and assurance evidence must not be promoted to permission or economic proofing.

## Failure

IdentityEvidenceUnknown cannot grant authentication or access.

## Acceptance fixture TRUST5-089-A1

Authenticated caller with denied Book write yields zero effects.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Reconciled source-bound design clarification (NotRun)

Pinned source: [rust/crates/platform/identity/IDENTITY-CONTRACT.md:15](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/identity/IDENTITY-CONTRACT.md#L15).

Observed source: Pinned platform contract explicitly separates authentication evidence from permission and economic proof.

Required boundary: A scoped status observation from the platform Identity owner is not a matching current protected-action decision. Missing or stale independently supplied authorization result blocks handoff and no effect occurs; do not handle actual credentials or infer economic proof.

**File-specific proposed acceptance (NotRun):** Toy principal descriptor P has observed identity status and a separate owner result Unknown for Book B. View preserves identity observation but protected request remains blocked; no financial effect or session change.

No runtime or authority approval inferred from static source.

## Preserved archived design additions (historical; NotRun)

## Ownership

This file owns authentication and session evidence handoff.

## Does not own

This file does not own durable journal effects, external payments or unrelated scope grants.

## Invariants

Revision 74 source evidence: Pinned source rust/crates/platform/identity/IDENTITY-CONTRACT.md (blob 2706ebd0951564b56359071896e5fccecef113fd): The pinned tree publishes separate Platform Identity contract and designs alongside session and recovery implementation.

Required behavior: Keep legacy interfaces while qualifying current account, principal and session state at protected operation.

Revision 45 source observation at 2187ba166dcc (blob 2706ebd0951564b56359071896e5fccecef113fd): Hosted sessions and identity verification have native modules.
Proposed protected behavior: Verified identity and session freshness are necessary context, not Book membership or approval.

## Integration

```text
verified scoped authority evidence
   ↓
authentication and session evidence handoff
   ↓
authorized effect and evidence owners
```

## Scalability

No semantic limit is imposed on eligible scopes, grants or evidence history. Apply bounded work budgets.

## Determinism

Pin immutable revisions and deterministic decision inputs.

## Resource safety

Use bounded Safe Rust work; never log credentials or wait on remote dependencies under write locks.

## Errors

Distinguish denied, incomplete, stale, unavailable and unknown effect.

## Serialization

Keep scope, canonical effect digest, authority revision and proof type distinct. Exclude secrets and raw claims from evidence projections.

## Testing

Proposed acceptance IDs TA04, TA11, TA12 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

IA74-01 (NotRun): An account recovery operation is interrupted after the owner consumes its validated proof. Expected: Original scoped operation returns its recorded result or stays unresolved. No second effect or restoration of unrelated access. IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history. IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk.


---




#### Revision 74: Identity and permission qualification

Pinned source rust/crates/platform/identity/IDENTITY-CONTRACT.md (blob 2706ebd0951564b56359071896e5fccecef113fd): The pinned tree publishes separate Platform Identity contract and designs alongside session and recovery implementation.

Proposed: Keep legacy interfaces while qualifying current account, principal and session state at protected operation.

Acceptance: IA74-01 (NotRun): An account recovery operation is interrupted after the owner consumes its validated proof. Expected: Original scoped operation returns its recorded result or stays unresolved. No second effect or restoration of unrelated access. IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history. IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk.
