# Ownership

This file owns the documentary facade for issuer/source/acquisition/custody evidence attribution descriptions. Exact revised architecture: rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 594, bytes verified f92f21c. Direct child owner-local contracts are present in the composed design preview:

- rust/crates/domains/identity/src/evidence/provenance/issuer_reference.rs.md
- rust/crates/domains/identity/src/evidence/provenance/source_reference.rs.md
- rust/crates/domains/identity/src/evidence/provenance/acquisition_method.rs.md
- rust/crates/domains/identity/src/evidence/provenance/acquisition_time.rs.md
- rust/crates/domains/identity/src/evidence/provenance/custody_binding.rs.md

These paths define the descriptive facade surface. Each child retains its own precise responsibility.

# Does not own

No actual identity data, secret, protected evidence, authorization, identity proof, legal or financial decision, real integration, record mutation, data disclosure, scheduling or active code. The facade must not duplicate authoritative owner components or implement its children.

# Invariants

- Issuer, source, acquisition kind/time and custody references remain independently scoped and not proof of integrity/identity.
- Every child named above has its exact owner-local design companion; this proves documentary closure only.
- Child observation states, kinds, editions, scopes and authoritative owner references remain distinct.

# Integration

```text
synthetic owner-attributed scope/descriptor metadata
    ↓
evidence/provenance descriptive facade
    ↓
exact typed child design contracts above
```

No operational workflow or real data exchange is specified.

# Scalability

No semantic limit is imposed on independent scope-qualified evidence/provenance descriptions and child observation references. Physical runtime/storage resource governance stays with authoritative components.

# Determinism

The same child scope, reference kind, edition, and owner-attributed observation retain the same meaning. Distinct outcomes must remain visible; presence of child contracts cannot turn unrun child cases into passing tests.

# Resource safety

Use entirely fictional metadata labels without credentials, actual personal data, record contents, providers, live queries, protected authorities or external communication. No actual operations executed.

# Errors

A missing expected child contract, incompatible scope/edition or absent owner observation is an unresolved documentary qualification failure. No favorable operational decision follows.

# Serialization

The facade names independent child contract references and their scope/edition/status metadata. It does not create a shared credential, storage, wire or evidence-payload format.

# Testing

Proposed facade semantic case ID144-FACADE-7581 — NotRun: Mock same issuer label, acquisition v1 vs v2 and custody Unknown; no verified provenance result. Direct child-path closure was checked separately; semantic and actual runtime acceptance remain NotRun.
