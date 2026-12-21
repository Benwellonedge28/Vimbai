# Ownership

This file owns the proposed typed domain identity reference interface for compromised_evidence_reference at src/evidence/inconsistencies/compromised_evidence_reference.rs. Exact revised architecture: rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 606, pinned bytes checked f92f21c. CompromisedEvidenceObservation {evidence_revision_ref, claimed_compromise_scope, owner_observation_ref?, reported_status}

# Does not own

This file does not own actual identity data, credentials, protected evidence content, legal or access decisions, authorization, financial effects, active code/configuration, data disclosure, provider operations or live workload execution. Domain Identity owns economic identity descriptor meaning; relevant authoritative owners retain their actual decisions and behavior.

# Invariants

- Compromise observation is not determinate fraud, actual content inspection or identity rejection; source evidence remains separately attributed.
- Scope, reference kind, edition and owner attribution remain explicit.
- Documentary qualification is not implementation, successful test execution or authority.

# Integration

```text
synthetic owner-attributed reference description
    ↓
compromised_evidence_reference abstract domain-specific interface
    ↓
design review/evidence consumer
```

No actual operation or real data processing is specified.

# Scalability

No semantic limit is imposed on the number of typed scope-specific compromised_evidence_reference descriptions. Existing resource governance belongs to Runtime/Database and actual owning components.

# Determinism

Equal synthetic reference metadata and owner-observation states retain meaning. Missing, Unknown, NotRun and reported outcomes stay distinct; unlike scope or edition may not merge merely because a label matches.

# Resource safety

Only invented descriptor labels, no personal records, real identifiers, credential material, actual evidence, authority operations, private information, network endpoints, live queries or external communication.

# Errors

Missing owner attribution, mismatched scope/edition, absent or unsupported observation is a separate unresolved descriptor state. Retain an upstream negative result as an observation, not a new governance decision.

# Serialization

Illustrative typed fields in Ownership are metadata-reference, scope, edition and reported-state descriptions. Preserve absent versus explicit Unknown. No credential, actual record, wire or persistence format defined.

# Testing

Proposed synthetic case ID144-7562 — NotRun: Mock E1 status described suspect, owner result Unknown; E2 unrelated. No verified adverse finding. No actual identity, protected operation or runtime behavior tested.
