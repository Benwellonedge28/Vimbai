# Ownership

This file owns the documentary facade for legacy profile/subject/identifier/document/verification/risk/timestamp/income and metadata migration composition. Exact revised architecture: rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md line 1912, bytes verified f92f21c. Direct child owner-local contracts are present in the composed design preview:

- rust/crates/domains/identity/src/migration/migration_plan.rs.md
- rust/crates/domains/identity/src/migration/legacy_profile.rs.md
- rust/crates/domains/identity/src/migration/legacy_subject_reference.rs.md
- rust/crates/domains/identity/src/migration/legacy_identifier.rs.md
- rust/crates/domains/identity/src/migration/legacy_document_reference.rs.md
- rust/crates/domains/identity/src/migration/legacy_verification_status.rs.md
- rust/crates/domains/identity/src/migration/legacy_risk_score.rs.md
- rust/crates/domains/identity/src/migration/legacy_timestamp.rs.md
- rust/crates/domains/identity/src/migration/legacy_income_value.rs.md
- rust/crates/domains/identity/src/migration/duplicate_profile_resolution.rs.md
- rust/crates/domains/identity/src/migration/historical_verification_evidence.rs.md
- rust/crates/domains/identity/src/migration/migration_validation.rs.md
- rust/crates/domains/identity/src/migration/migration_checkpoint.rs.md
- rust/crates/domains/identity/src/migration/migration_receipt.rs.md
- rust/crates/domains/identity/src/migration/reconciliation.rs.md

These paths define the descriptive facade surface. Each child retains its own precise responsibility.

# Does not own

No actual identity data, secret, protected evidence, authorization, identity proof, legal or financial decision, real integration, record mutation, data disclosure, scheduling or active code. The facade must not duplicate authoritative owner components or implement its children.

# Invariants

- Preserve legacy refs, historical evidence and owner attribution; old document count does not establish stronger assurance or actual completed migration.
- Every child named above has its exact owner-local design companion; this proves documentary closure only.
- Child observation states, kinds, editions, scopes and authoritative owner references remain distinct.

# Integration

```text
synthetic owner-attributed scope/descriptor metadata
    ↓
migration descriptive facade
    ↓
exact typed child design contracts above
```

No operational workflow or real data exchange is specified.

# Scalability

No semantic limit is imposed on independent scope-qualified migration descriptions and child observation references. Physical runtime/storage resource governance stays with authoritative components.

# Determinism

The same child scope, reference kind, edition, and owner-attributed observation retain the same meaning. Distinct outcomes must remain visible; presence of child contracts cannot turn unrun child cases into passing tests.

# Resource safety

Use entirely fictional metadata labels without credentials, actual personal data, record contents, providers, live queries, protected authorities or external communication. No actual operations executed.

# Errors

A missing expected child contract, incompatible scope/edition or absent owner observation is an unresolved documentary qualification failure. No favorable operational decision follows.

# Serialization

The facade names independent child contract references and their scope/edition/status metadata. It does not create a shared credential, storage, wire or evidence-payload format.

# Testing

Proposed facade semantic case ID144-FACADE-7929 — NotRun: Mock migrated descriptors expected 3 refs, owner observation 2 with one unresolved; validation incomplete, no actual migration. Direct child-path closure was checked separately; semantic and actual runtime acceptance remain NotRun.
