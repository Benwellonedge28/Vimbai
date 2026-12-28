# Ownership

This file owns the proposed typed domain identity reference interface for external_authority at src/identity_exchange/external_authority.rs. Exact revised architecture: rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 1141, pinned bytes checked f92f21c. ExternalAuthorityDescriptorRef {source_namespace_ref, authority_kind_ref, claim_scope_ref, edition, owner_observation_state}

# Does not own

This file does not own actual identity data, credentials, protected evidence content, legal or access decisions, authorization, financial effects, active code/configuration, data disclosure, provider operations or live workload execution. Domain Identity owns economic identity descriptor meaning; relevant authoritative owners retain their actual decisions and behavior.

# Invariants

- Authority descriptor does not establish legal competence, trust or permitted exchange; source owner remains independently attributed.
- Scope, reference kind, edition and owner attribution remain explicit.
- Documentary qualification is not implementation, successful test execution or authority.

# Integration

```text
synthetic owner-attributed reference description
    ↓
external_authority abstract domain-specific interface
    ↓
design review/evidence consumer
```

No actual operation or real data processing is specified.

# Scalability

No semantic limit is imposed on the number of typed scope-specific external_authority descriptions. Existing resource governance belongs to Runtime/Database and actual owning components.

# Determinism

Equal synthetic reference metadata and owner-observation states retain meaning. Missing, Unknown, NotRun and reported outcomes stay distinct; unlike scope or edition may not merge merely because a label matches.

# Resource safety

Only invented descriptor labels, no personal records, real identifiers, credential material, actual evidence, authority operations, private information, network endpoints, live queries or external communication.

# Errors

Missing owner attribution, mismatched scope/edition, absent or unsupported observation is a separate unresolved descriptor state. Retain an upstream negative result as an observation, not a new governance decision.

# Serialization

Illustrative typed fields in Ownership are metadata-reference, scope, edition and reported-state descriptions. Preserve absent versus explicit Unknown. No credential, actual record, wire or persistence format defined.

# Testing

Proposed synthetic case ID144-7712 — NotRun: Mock A1 in N1 and A1 N2 share label but distinct namespaces/scopes. No actual identity, protected operation or runtime behavior tested.

## Candidate 146: pending documentary reference clarification

This appendix proposes narrow reference-description extensions for owner adoption. Existing contracts and limits of authority remain authoritative; no implementation, active policy, authorization, actual data processing, or live operation is introduced. All examples are invented metadata. Preserve predecessor bytes and existing test statuses. Reference-field names are illustrative only; no wire schema or storage mechanism is defined.

**Legacy capability:** `rust/crates/domains/identity/src/distributed/authority_transfer.rs` (source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:4554`).

Proposed TransferObservationReference: original authority descriptor, proposed successor descriptor, scope, effective edition, cited external owner result and observation availability. Transfer evidence describes a change of issuer authority, not a transfer of credentials, permissions, actual records or historic provenance. Two incompatible successor references for one edition remain attributed and unresolved.

Fixture A146-R01: namespace A has proposed successors B and C under the same claim scope and effective edition; neither owner result is available. Expected: both proposals retained, effective transfer Unknown, historic A provenance unchanged. **NotRun**; documentary oracle, not runtime evidence.
