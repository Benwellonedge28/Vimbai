# Ownership

This file owns the design contract for opaque documentary association to economic participant. The planned source placement is `rust/crates/domains/identity/src/counterparties/transaction_binding/identity_evidence_binding.rs`, listed in `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` at line 923 (21\. Counterparties). This companion specifies documentary record semantics only, not active processing or assurance behavior.

# Does not own

This file does not own Platform Identity accounts or credentials, current authentication, permission evaluation, Security decisions, Tenancy grants, external data collection, confidential attribute values, financial posting or evidence validation. It does not create a duplicate repository or an independent source of authority.

# Invariants

- Distinct economic record references retain their source namespace, recorded revision and explicit unresolved status; a reference is not equivalent to proof.
- For this contract: Evidence reference changes after earlier financial record. The earlier association stays attributable.
- Recording a business reference cannot establish operational permission, legal entitlement, or a posted financial effect.

# Integration

```text
economic record source (opaque documentary reference)
    ↓
counterparties/transaction_binding/identity_evidence_binding
    ↓
domain identity administrative reference consumer
```

Only existing approved owner contracts may provide the documentary reference. The consumer must not reinterpret it as a current Security decision or as an authoritative financial receipt.

# Scalability

No semantic limit is imposed on the number of independent documentary references for opaque documentary association to economic participant. Resource capacity is handled by existing owner-managed storage and explicit resource budgets; resource exhaustion does not justify discarding historical entries.

# Determinism

For an identical set of source record references, recorded revisions and explicit unresolved markers, the documentary interpretation does not depend on incidental display labels or arrival order. This does not prescribe an authentication or assessment algorithm.

# Resource safety

Use only opaque references and record annotations; the design requires no original confidential documents, personal identifiers, credentials, external access, network requests or biometric material. No protected fields are to be included in diagnostics.

# Errors

A missing reference remains unresolved, a contradictory source annotation remains disputed, and an unsupported source format remains unqualified. These conditions are distinct from an established source fact; no inferred grant, assurance upgrade or financial result is permitted.

# Serialization

Preserve the reference type, source namespace, original revision, documentary effective and recorded dates where supplied, and unknown/disputed annotations. Reuse canonical Common/date and approved storage contracts, not a newly invented wire schema. Do not serialize raw sensitive source values.

# Testing

Proposed DI138-7399 (NotRun). Fixture: Evidence reference changes after earlier financial record. Expected: The earlier association stays attributable. Check the distinct documentary reference identities and their recorded revisions, not only counts or display strings. No runtime implementation or protected-operation approval is implied by this fixture.


---

## Decision supplement ID146 — proposed owner-local preservation (not adopted)

Predecessor SHA-256: `6e91ed97af1a75924328d541f31f89ee92050e0e806a331d460dd54f48b0d4d9`.
Exact canonical source companion: `rust/crates/domains/identity/src/counterparties/transaction_binding/identity_evidence_binding.rs.md` (revised master line 923).
Proposal basis: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` lines 920–924,2749, `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` named roles: rust/crates/domains/identity/src/screening/applicable_requirements.rs (991); rust/crates/domains/identity/src/screening/identity_eligibility.rs (992); rust/crates/domains/identity/src/screening/transaction_context.rs (988). Both original master documents remain source references. This supplement proposes a documentary contract; owner approval, compatibility review and actual implementation remain separate.

### Ownership

This file owns the following proposed refinement of its existing documentary role: Extend opaque participant evidence binding to preserve independent purpose-scoped identity requirement observation. Proposed ParticipantRequirementObservation {participant_ref, transaction_context_ref, purpose_ref, policy_revision_ref, evidence_revision_refs, owner_requirement_ref, valid_scope_ref, owner_result_ref?, owner_reported_state: Satisfied/Unsatisfied/Indeterminate}. This is a documentary result binding only; classify no real person or transaction. Distinct from transaction monitoring result, external compliance, risk, approval and posting.

### Does not own

This file does not own authentication credentials, real personal information, legal or operational authority, biometric methods or data, protected record processing, actual screening, payment or accounting effects, active policy/configuration or data mutation. It creates no duplicate authority, new dependency, active route or runtime operation. Existing implementation and prior documentation remain unchanged pending coordinated approval.

### Invariants

Keep original scope, record identity, source revision and independent authority evidence distinguishable. Input opaque context and participant, owner requirement/result refs and validity observation; output scope-matched requirement observation or explicit indeterminate. Same participant can have separate contexts and requirements; no payload, amount or money handling. No permission or legal determination is inferred. Unknown, missing, qualified current and historical states remain distinct. No inferred owner result from mere presence of a reference.

### Integration

```text
synthetic owner-attributed observations and exact scoped references
    ↓
counterparties/transaction_binding/identity_evidence_binding preservation observation adapter (proposed)
    ↓
documentary consumer / authorized owner-evidence result
```

Input opaque context and participant, owner requirement/result refs and validity observation; output scope-matched requirement observation or explicit indeterminate. Same participant can have separate contexts and requirements; no payload, amount or money handling. No permission or legal determination is inferred. The external authority remains responsible for its own result and any real effect.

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

**Proposed; NotRun.** ID146-TXN-01: participant P1 has context A with supplied qualified requirement observation and context B absent policy result; B remains Indeterminate regardless of A. A stale evidence revision cannot be reused as current. Attempted use as posting authorization must be rejected as unrelated scope. Compare exact record identities, scope, source revision and independent observation state; no runtime or production qualification asserted.
