# Ownership

This file owns the proposed typed design of `organisational_requirement_binding` at `src/policies/external_requirements/organisational_requirement_binding.rs`. Exact revised master `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1272, bytes verified f92f21c4bca020860b7ecc05f7cb6133a3fa2a87. OrganisationRequirementReferenceBinding {policy_edition, organisation_scope_ref, owner_requirement_ref, reported_state}

# Does not own

No actual records, personal attributes, evidence contents, credential material, identity proof mechanism, cryptographic operation, legal determination, permission/authority decision, active configuration, database mutation, disclosure or runtime operation is owned. Domain Identity describes economic identity semantics; authoritative providers, Security, Compliance and other components retain their responsibilities.

# Invariants

- Organisation requirement source and domain identity assessment remain independent; cannot grant or enforce organisational authority.
- Typed reference kinds/editions and claimed scope remain attributed; absent owner result stays explicit Unknown or NotRun.
- A design contract does not implement, execute or independently qualify runtime behavior.

# Integration

```text
fictional typed requirement, claim or owner-observation reference
    ↓
organisational_requirement_binding proposed descriptive domain identity interface
    ↓
design verification and evidence consumer
```

Only abstract metadata references are represented; no real data, operation or authority handoff occurs.

# Scalability

No semantic limit is imposed on the number of scoped `organisational_requirement_binding` reference entries. Resource governance and actual execution belong to Runtime/Database and existing owner interfaces.

# Determinism

Identical synthetic metadata and reported state preserve owner/edition/scope semantics. Distinct declared scope, missing observations, Unknown, NotRun and reported outcomes remain distinguishable rather than merged by display label.

# Resource safety

Use fictional inert descriptors only, with no real identity records, evidence, credential details, secure operations, actual permission checks, personal data, queries, live endpoints or external communications.

# Errors

An unmatched owner, edition or scope, missing evidence or unreported status remains a separately visible unresolved description. Owner-reported negatives remain attributed, not converted into a new decision or authority.

# Serialization

The illustrative typed fields stated in Ownership describe reference kinds, declared scopes, owner attribution and reported statuses. Preserve absent versus Unknown. No actual data serialization, credential format, provider protocol, wire or persistence mechanism is defined.

# Testing

Proposed synthetic case `ID143-7980` — NotRun: Mock O1 requirement scope K1, O2 K2; no evaluation or policy decision follows. This case specifies the abstract interface and state distinction only; actual operations and runtime evidence remain NotRun.
