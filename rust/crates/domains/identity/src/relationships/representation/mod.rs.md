# Ownership

This file owns the descriptive facade for representation descriptor, subject, evidence, scope, validity, verification and termination observation composition. Exact revised architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1032; source master byte-checked f92f21c. Its direct child design contracts are complete in the composed documentary preview:

- `representative.rs.md`: `rust/crates/domains/identity/src/relationships/representation/representative.rs.md`
- `represented_subject.rs.md`: `rust/crates/domains/identity/src/relationships/representation/represented_subject.rs.md`
- `representation_evidence.rs.md`: `rust/crates/domains/identity/src/relationships/representation/representation_evidence.rs.md`
- `representation_scope.rs.md`: `rust/crates/domains/identity/src/relationships/representation/representation_scope.rs.md`
- `representation_validity.rs.md`: `rust/crates/domains/identity/src/relationships/representation/representation_validity.rs.md`
- `representation_verification.rs.md`: `rust/crates/domains/identity/src/relationships/representation/representation_verification.rs.md`
- `termination_evidence.rs.md`: `rust/crates/domains/identity/src/relationships/representation/termination_evidence.rs.md`

This facade composes child interface references only. Child modules retain their separate ownership.

# Does not own

This facade does not own actual identity records, personal information, credential processing, permission or legal decisions, active configuration, operations or runtime behavior, and never duplicates child functionality or external owner components.

# Invariants

- Representation claim and verification remain scope/version qualified and cannot independently confer legal authority.
- A facade's documented surface consists of the exact named child references above; no extra member is inferred, and closed coverage is documentary only.
- Child evidence/status remains independently attributable by scope and edition.

# Integration

```text
domain identity synthetic typed-descriptor consumer or producer
    ↓
relationships/representation documentary facade
    ↓
exact owner-local child contracts listed in Ownership
```

# Scalability

No semantic limit is imposed on the number of independently scoped facade observations, reference descriptions or child-specific evidence entries. The facade is composition rather than runtime or physical resource management.

# Determinism

The same named child interface scope, reference editions and reported states retain the same meaning. A missing child contract would break documentary closure; a favorable result in one child cannot be promoted to any other.

# Resource safety

Review uses only synthetic reference descriptions. No actual identity, credentials, policy data, endpoints, accounting record, evidence contents or live operations. Child owners retain actual resource policies.

# Errors

An unresolved child reference, missing owner observation or incompatible scope remains an explicit documentary gap; no successful runtime, authorization or completeness claim follows. Do not hide missing child status in an aggregate label.

# Serialization

The facade design names child contract references and their independent edition/scope/result labels; it does not define a new shared wire model, persistence, or any credential/identity payload.

# Testing

Proposed facade-closure case `ID142-FACADE-8126` — NotRun: Mock representation scope K1 reported with validity Unknown and verification NotRun; no actual grant or revocation. Documentary direct-child path presence was separately checked for the above list; proposed semantic acceptance/runtime tests remain NotRun.
