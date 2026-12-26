# Ownership

This file owns the proposed typed domain identity reference interface for issuer_acceptance_binding at src/identity_exchange/equivalence/issuer_acceptance_binding.rs. Exact revised architecture: rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 1156, pinned bytes checked f92f21c. IssuerAcceptanceObservationRef {issuer_descriptor_ref, exchange_scope_ref, policy_edition, owner_result_state}

# Does not own

This file does not own actual identity data, credentials, protected evidence content, legal or access decisions, authorization, financial effects, active code/configuration, data disclosure, provider operations or live workload execution. Domain Identity owns economic identity descriptor meaning; relevant authoritative owners retain their actual decisions and behavior.

# Invariants

- Security owns trust and disclosure restrictions; Identity only describes attributed issuer-scope observation without acceptance procedure.
- Scope, reference kind, edition and owner attribution remain explicit.
- Documentary qualification is not implementation, successful test execution or authority.

# Integration

```text
synthetic owner-attributed reference description
    ↓
issuer_acceptance_binding abstract domain-specific interface
    ↓
design review/evidence consumer
```

No actual operation or real data processing is specified.

# Scalability

No semantic limit is imposed on the number of typed scope-specific issuer_acceptance_binding descriptions. Existing resource governance belongs to Runtime/Database and actual owning components.

# Determinism

Equal synthetic reference metadata and owner-observation states retain meaning. Missing, Unknown, NotRun and reported outcomes stay distinct; unlike scope or edition may not merge merely because a label matches.

# Resource safety

Only invented descriptor labels, no personal records, real identifiers, credential material, actual evidence, authority operations, private information, network endpoints, live queries or external communication.

# Errors

Missing owner attribution, mismatched scope/edition, absent or unsupported observation is a separate unresolved descriptor state. Retain an upstream negative result as an observation, not a new governance decision.

# Serialization

Illustrative typed fields in Ownership are metadata-reference, scope, edition and reported-state descriptions. Preserve absent versus explicit Unknown. No credential, actual record, wire or persistence format defined.

# Testing

Proposed synthetic case ID144-7703 — NotRun: Mock issuer I1 reported acceptability scope K1, K2 Unknown. No actual acceptance or permission. No actual identity, protected operation or runtime behavior tested.

## Candidate 146: pending documentary reference clarification

This appendix proposes narrow reference-description extensions for owner adoption. Existing contracts and limits of authority remain authoritative; no implementation, active policy, authorization, actual data processing, or live operation is introduced. All examples are invented metadata. Preserve predecessor bytes and existing test statuses. Reference-field names are illustrative only; no wire schema or storage mechanism is defined.

**Legacy capability:** `rust/crates/domains/identity/src/federation/trust/trust_agreement.rs` (source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:4325`).

Permit an immutable cited agreement-reference, authoritative owner attribution, version, effective interval, applicability scope and reported status within issuer acceptance metadata. This reference identifies external evidence only; agreement creation, legal validity, trust approval and activation remain outside this module.

Fixture A146-R07: agreement G7 has a future effective edition and no reported active result. Expected: reference retained, applicable acceptance Unknown, no trust activation claimed. **NotRun**; documentary oracle, not runtime evidence.

**Legacy capability:** `rust/crates/domains/identity/src/federation/trust/trust_revocation.rs` (source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:4329`).

Allow an owner-attributed withdrawal reference to identify the exact agreement version, effective observation edition and affected accepted scope. Historical acceptance observations remain intact, while a withdrawal report is not a substitute for separately evidenced current status.

Fixture A146-R08: G8 version 2 scope X is historically accepted and later reported withdrawn; remote current observation absent. Expected: old acceptance and withdrawal independently represented; no current favorable status or alternative agreement inferred. **NotRun**; documentary oracle, not runtime evidence.

**Legacy capability:** `rust/crates/domains/identity/src/federation/trust/trust_scope.rs` (source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md:4326`).

Record issuer namespace and accepted claim-kind, purpose, persona-scope and agreement/policy edition as independent metadata alongside the owner result. A scope reference describes only the applicable reported result; no scope extension, disclosure, authentication or legal authority follows from agreement presence.

Fixture A146-R09: agreement Q9 has reported acceptance for claim-kind X and purpose P only; reference Y uses purpose P. Expected: X retained as scoped observation; Y unresolved, no permission inferred. **NotRun**; documentary oracle, not runtime evidence.
