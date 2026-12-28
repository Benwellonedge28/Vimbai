> **Do not create this Rust file.** It comes from the earlier identity design. [`subjects/institutional/international_entity_reference.rs`](international_entity_reference.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the design contract for descriptive international organisation record shape. The planned source placement is `rust/crates/domains/identity/src/subjects/institutional/international_organisation.rs`, listed in `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` at line 3584 (12\. Subject management). This companion specifies documentary record semantics only, not active processing or assurance behavior.

# Does not own

This file does not own Platform Identity accounts or credentials, current authentication, permission evaluation, Security decisions, Tenancy grants, external data collection, confidential attribute values, financial posting or evidence validation. It does not create a duplicate repository or an independent source of authority.

# Invariants

- Distinct economic record references retain their source namespace, recorded revision and explicit unresolved status; a reference is not equivalent to proof.
- For this contract: An international body changes descriptive classification. Original revision remains attributable.
- Recording a business reference cannot establish operational permission, legal entitlement, or a posted financial effect.

# Integration

```text
economic record source (opaque documentary reference)
    ↓
subjects/institutional/international_organisation
    ↓
domain identity administrative reference consumer
```

Only existing approved owner contracts may provide the documentary reference. The consumer must not reinterpret it as a current Security decision or as an authoritative financial receipt.

# Scalability

No semantic limit is imposed on the number of independent documentary references for descriptive international organisation record shape. Resource capacity is handled by existing owner-managed storage and explicit resource budgets; resource exhaustion does not justify discarding historical entries.

# Determinism

For an identical set of source record references, recorded revisions and explicit unresolved markers, the documentary interpretation does not depend on incidental display labels or arrival order. This does not prescribe an authentication or assessment algorithm.

# Resource safety

Use only opaque references and record annotations; the design requires no original confidential documents, personal identifiers, credentials, external access, network requests or biometric material. No protected fields are to be included in diagnostics.

# Errors

A missing reference remains unresolved, a contradictory source annotation remains disputed, and an unsupported source format remains unqualified. These conditions are distinct from an established source fact; no inferred grant, assurance upgrade or financial result is permitted.

# Serialization

Preserve the reference type, source namespace, original revision, documentary effective and recorded dates where supplied, and unknown/disputed annotations. Reuse canonical Common/date and approved storage contracts, not a newly invented wire schema. Do not serialize raw sensitive source values.

# Testing

Proposed DI138-8210 (NotRun). Fixture: An international body changes descriptive classification. Expected: Original revision remains attributable. Check the distinct documentary reference identities and their recorded revisions, not only counts or display strings. No runtime implementation or protected-operation approval is implied by this fixture.
