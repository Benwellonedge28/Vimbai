# Ownership

This file owns the documentary facade for subject kind/reference/status/classification, natural/legal/collective/institutional subject descriptor composition. Exact revised architecture: rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 319, bytes verified f92f21c. Direct child owner-local contracts are present in the composed design preview:

- rust/crates/domains/identity/src/subjects/subject.rs.md
- rust/crates/domains/identity/src/subjects/subject_type.rs.md
- rust/crates/domains/identity/src/subjects/subject_reference.rs.md
- rust/crates/domains/identity/src/subjects/subject_registry.rs.md
- rust/crates/domains/identity/src/subjects/subject_classification.rs.md
- rust/crates/domains/identity/src/subjects/subject_status.rs.md
- rust/crates/domains/identity/src/subjects/validation.rs.md
- rust/crates/domains/identity/src/subjects/natural_person/mod.rs.md
- rust/crates/domains/identity/src/subjects/legal_entity/mod.rs.md
- rust/crates/domains/identity/src/subjects/collective/mod.rs.md
- rust/crates/domains/identity/src/subjects/institutional/mod.rs.md

These paths define the descriptive facade surface. Each child retains its own precise responsibility.

# Does not own

No actual identity data, secret, protected evidence, authorization, identity proof, legal or financial decision, real integration, record mutation, data disclosure, scheduling or active code. The facade must not duplicate authoritative owner components or implement its children.

# Invariants

- Economic participation categories independent of actual verified identity, operational account or legal competence.
- Every child named above has its exact owner-local design companion; this proves documentary closure only.
- Child observation states, kinds, editions, scopes and authoritative owner references remain distinct.

# Integration

```text
synthetic owner-attributed scope/descriptor metadata
    ↓
subjects descriptive facade
    ↓
exact typed child design contracts above
```

No operational workflow or real data exchange is specified.

# Scalability

No semantic limit is imposed on independent scope-qualified subjects descriptions and child observation references. Physical runtime/storage resource governance stays with authoritative components.

# Determinism

The same child scope, reference kind, edition, and owner-attributed observation retain the same meaning. Distinct outcomes must remain visible; presence of child contracts cannot turn unrun child cases into passing tests.

# Resource safety

Use entirely fictional metadata labels without credentials, actual personal data, record contents, providers, live queries, protected authorities or external communication. No actual operations executed.

# Errors

A missing expected child contract, incompatible scope/edition or absent owner observation is an unresolved documentary qualification failure. No favorable operational decision follows.

# Serialization

The facade names independent child contract references and their scope/edition/status metadata. It does not create a shared credential, storage, wire or evidence-payload format.

# Testing

Proposed facade semantic case ID144-FACADE-8225 — NotRun: Mock subject kind household H1 and legal entity H1 same label but separate kinds, no actual records. Direct child-path closure was checked separately; semantic and actual runtime acceptance remain NotRun.
