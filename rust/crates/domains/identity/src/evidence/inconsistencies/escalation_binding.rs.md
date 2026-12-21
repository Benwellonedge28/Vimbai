# Ownership

This file owns the proposed typed domain identity reference interface for escalation_binding at src/evidence/inconsistencies/escalation_binding.rs. Exact revised architecture: rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 607, pinned bytes checked f92f21c. InconsistencyEscalationReference {inconsistency_ref, scope_ref, owner_escalation_observation_ref?, reported_state}

# Does not own

This file does not own actual identity data, credentials, protected evidence content, legal or access decisions, authorization, financial effects, active code/configuration, data disclosure, provider operations or live workload execution. Domain Identity owns economic identity descriptor meaning; relevant authoritative owners retain their actual decisions and behavior.

# Invariants

- Escalation descriptor is not actual communication or risk/fraud decision; Risk/Compliance owns relevant determination.
- Scope, reference kind, edition and owner attribution remain explicit.
- Documentary qualification is not implementation, successful test execution or authority.

# Integration

```text
synthetic owner-attributed reference description
    ↓
escalation_binding abstract domain-specific interface
    ↓
design review/evidence consumer
```

No actual operation or real data processing is specified.

# Scalability

No semantic limit is imposed on the number of typed scope-specific escalation_binding descriptions. Existing resource governance belongs to Runtime/Database and actual owning components.

# Determinism

Equal synthetic reference metadata and owner-observation states retain meaning. Missing, Unknown, NotRun and reported outcomes stay distinct; unlike scope or edition may not merge merely because a label matches.

# Resource safety

Only invented descriptor labels, no personal records, real identifiers, credential material, actual evidence, authority operations, private information, network endpoints, live queries or external communication.

# Errors

Missing owner attribution, mismatched scope/edition, absent or unsupported observation is a separate unresolved descriptor state. Retain an upstream negative result as an observation, not a new governance decision.

# Serialization

Illustrative typed fields in Ownership are metadata-reference, scope, edition and reported-state descriptions. Preserve absent versus explicit Unknown. No credential, actual record, wire or persistence format defined.

# Testing

Proposed synthetic case ID144-7565 — NotRun: Mock discrepancy D1 unresolved, escalation request described not completed. No alert or fraud decision. No actual identity, protected operation or runtime behavior tested.
