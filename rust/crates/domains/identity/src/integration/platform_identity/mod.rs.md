# Ownership

This file owns the descriptive facade for operational account/actor and subject-account association description handoff. Exact revised architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1512; source master byte-checked f92f21c. Its direct child design contracts are complete in the composed documentary preview:

- `account_reference.rs.md`: `rust/crates/domains/identity/src/integration/platform_identity/account_reference.rs.md`
- `authenticated_actor_reference.rs.md`: `rust/crates/domains/identity/src/integration/platform_identity/authenticated_actor_reference.rs.md`
- `subject_account_binding.rs.md`: `rust/crates/domains/identity/src/integration/platform_identity/subject_account_binding.rs.md`

This facade composes child interface references only. Child modules retain their separate ownership.

# Does not own

This facade does not own actual identity records, personal information, credential processing, permission or legal decisions, active configuration, operations or runtime behavior, and never duplicates child functionality or external owner components.

# Invariants

- Platform Identity owns operational actor references; economic subject association and authentication/authorization remain distinct.
- A facade's documented surface consists of the exact named child references above; no extra member is inferred, and closed coverage is documentary only.
- Child evidence/status remains independently attributable by scope and edition.

# Integration

```text
domain identity synthetic typed-descriptor consumer or producer
    ↓
integration/platform_identity documentary facade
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

Proposed facade-closure case `ID142-FACADE-7790` — NotRun: Mock actor A1 known descriptor, economic subject E1 association Pending. No access or identity proof follows. Documentary direct-child path presence was separately checked for the above list; proposed semantic acceptance/runtime tests remain NotRun.
