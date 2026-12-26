# Ownership

This file owns the abstract typed design of `verification_case` at `src/verification/verification_case.rs`, based on `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 679. VerificationCaseRef describes case identity, claim-kind scope, requirement edition and reported case stage {Initiated, UnderAssessment, Completed, ReassessmentRequired, Unknown}. Completion and outcome are independent.

# Does not own

The authoritative component retains actual decisions and outcomes. This module has no credentials, identity data, legal decisions, data movement, grants, operational mechanisms, or ability to execute or mutate a record; it does not replace Security, Access Control, Database, Documents, Multimodal or Events.

# Invariants

- Completion stage does not imply every claim is verified, and case scope cannot be expanded by display name.
- Owner-attributed observation and a proposed interface description are separate.
- Type labels do not replace the owning contract or imply implemented behavior.

# Integration

```text
synthetic typed owner-observation references
    ↓
verification_case abstract record interface
    ↓
documentary and design-verification consumer
```

The interface exposes descriptive record metadata and explicit observation states only. No effect-producing call is defined.

# Scalability

No semantic limit is imposed on the number of typed `verification_case` reference entries. Any actual processing budgets remain with the authoritative owning components; these examples operate on invented descriptors.

# Determinism

For identical opaque reference kinds, editions and reported observations, the result description is identical. Unknown, missing, negative and positive owner observations must remain distinct, and scope differences may not be resolved by display labels.

# Resource safety

Use only synthetic opaque reference labels, with no actual data, credentials, network endpoints, personal attributes or operational state. This design neither performs proof processing nor requests mutation or external communication.

# Errors

Missing scope, absent owner attribution and mismatched editions yield a separate unresolved-description state. An upstream denied or failed outcome remains attributed to that owner; this interface neither issues a decision nor changes an observation.

# Serialization

Illustrative typed fields are precisely the reference, edition, kind and reported-state fields described in Ownership. Retain explicit Unknown distinct from missing and an owner-reported negative state. This document does not establish a wire format or serialize credentials or actual evidence.

# Testing

Proposed synthetic case `ID140B-8285` — NotRun: Mock case C1 covers claim K1 only and Completed stage with outcome Indeterminate; report must not mark K2 verified. Test uses inert typed descriptors only; no runtime behavior, policy or authority result has been executed.


---

## Decision supplement ID146 — proposed owner-local preservation (not adopted)

Predecessor SHA-256: `31ba2f4cbaf3d4848ed5965af03228ab19bec6c1bb766316e8f5a99df7feec93`.
Exact canonical source companion: `rust/crates/domains/identity/src/verification/verification_case.rs.md` (revised master line 679).
Proposal basis: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` lines 678–681,2744, `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` named roles: rust/crates/domains/identity/src/verification/lifecycle/initiation.rs (774). Both original master documents remain source references. This supplement proposes a documentary contract; owner approval, compatibility review and actual implementation remain separate.

### Ownership

This file owns the following proposed refinement of its existing documentary role: Make request vs independently observed initiation explicit in VerificationCaseRef. Add VerificationCaseInitiationObservation {request_ref, case_ref?, subject_claim_scope_ref, requirement_edition_ref, source_revision, owner_observation_ref?, reported_initiation_state}. A pending request is not creation/launch; proposed initiation deliberately correlates original request and separately attributed case observation. No additional verification engine.

### Does not own

This file does not own authentication credentials, real personal information, legal or operational authority, biometric methods or data, protected record processing, actual screening, payment or accounting effects, active policy/configuration or data mutation. It creates no duplicate authority, new dependency, active route or runtime operation. Existing implementation and prior documentation remain unchanged pending coordinated approval.

### Invariants

Keep original scope, record identity, source revision and independent authority evidence distinguishable. Input request descriptor and independently supplied case observation; output matched case observation or Unresolved/Mismatch; preserve exact original identity and requirement revision. Reuse current case/request contracts and never reissue a new operation from unknown status. Unknown, missing, qualified current and historical states remain distinct. No inferred owner result from mere presence of a reference.

### Integration

```text
synthetic owner-attributed observations and exact scoped references
    ↓
verification/verification_case preservation observation adapter (proposed)
    ↓
documentary consumer / authorized owner-evidence result
```

Input request descriptor and independently supplied case observation; output matched case observation or Unresolved/Mismatch; preserve exact original identity and requirement revision. Reuse current case/request contracts and never reissue a new operation from unknown status. The external authority remains responsible for its own result and any real effect.

### Scalability

No semantic limit is imposed on the number of legitimate scoped reference records by this proposal; bound resource use and work by explicit policy, preserve completeness and cancellation status.

### Determinism

Pin typed record identities, owner evidence revisions, requirement edition and subject/purpose scope; compare identical reference inputs and source snapshots deterministically. Do not infer a result from unavailable external observations.

### Resource safety

Future Safe Rust implementation, bounded reference validation and cleanup; no raw biometric/credential material, protected contents, live data access, external calls or actual state changes in this documentary proposal.

### Errors

Distinguish missing owner result, incompatible scope/revision, ambiguous mapping, unknown required semantics and incomplete work. Preserve original identity and history and return explicit unresolved observation, not success or authorization.

### Serialization

Version only the proposed typed opaque reference record. Retain original owner, scope, identity, edition, attributed result and explicit unknown status; no personal payload, private evidence content, executable instructions or inferred authority.

### Testing

**Proposed; NotRun.** ID146-VER-01: request Q1 has no case result and remains pending; a later observation for Q1 and case C1 may correlate if scope/revision match. Observation for Q2 cannot qualify Q1; no real verification initiation. Compare exact record identities, scope, source revision and independent observation state; no runtime or production qualification asserted.
