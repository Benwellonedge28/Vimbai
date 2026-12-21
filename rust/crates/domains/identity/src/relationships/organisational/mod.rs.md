# Ownership

This file owns the descriptive facade for organisational-role relationship reference composition. Exact revised architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1024; source master byte-checked f92f21c. Its direct child design contracts are complete in the composed documentary preview:

- `employee_reference.rs.md`: `rust/crates/domains/identity/src/relationships/organisational/employee_reference.rs.md`
- `director_reference.rs.md`: `rust/crates/domains/identity/src/relationships/organisational/director_reference.rs.md`
- `officer_reference.rs.md`: `rust/crates/domains/identity/src/relationships/organisational/officer_reference.rs.md`
- `trustee_reference.rs.md`: `rust/crates/domains/identity/src/relationships/organisational/trustee_reference.rs.md`
- `membership_reference.rs.md`: `rust/crates/domains/identity/src/relationships/organisational/membership_reference.rs.md`

This facade composes child interface references only. Child modules retain their separate ownership.

# Does not own

This facade does not own actual identity records, personal information, credential processing, permission or legal decisions, active configuration, operations or runtime behavior, and never duplicates child functionality or external owner components.

# Invariants

- Employee, director, officer, trustee and membership reference kinds remain distinct; Tenancy/Ownership and authority owners retain actual meaning.
- A facade's documented surface consists of the exact named child references above; no extra member is inferred, and closed coverage is documentary only.
- Child evidence/status remains independently attributable by scope and edition.

# Integration

```text
domain identity synthetic typed-descriptor consumer or producer
    ↓
relationships/organisational documentary facade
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

Proposed facade-closure case `ID142-FACADE-8111` — NotRun: Mock officer role R1 and membership role R1 share label but distinct relationships; no role grant. Documentary direct-child path presence was separately checked for the above list; proposed semantic acceptance/runtime tests remain NotRun.
