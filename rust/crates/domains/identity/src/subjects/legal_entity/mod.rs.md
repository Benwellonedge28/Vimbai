# Ownership

This file owns the descriptive facade for entity/legal-form/registration/incorporation/jurisdiction/legal-status/attribute-reference composition. Exact revised architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 337; source master byte-checked f92f21c. Its direct child design contracts are complete in the composed documentary preview:

- `entity.rs.md`: `rust/crates/domains/identity/src/subjects/legal_entity/entity.rs.md`
- `legal_form.rs.md`: `rust/crates/domains/identity/src/subjects/legal_entity/legal_form.rs.md`
- `registration.rs.md`: `rust/crates/domains/identity/src/subjects/legal_entity/registration.rs.md`
- `incorporation.rs.md`: `rust/crates/domains/identity/src/subjects/legal_entity/incorporation.rs.md`
- `jurisdiction.rs.md`: `rust/crates/domains/identity/src/subjects/legal_entity/jurisdiction.rs.md`
- `legal_status.rs.md`: `rust/crates/domains/identity/src/subjects/legal_entity/legal_status.rs.md`
- `attribute_references.rs.md`: `rust/crates/domains/identity/src/subjects/legal_entity/attribute_references.rs.md`

This facade composes child interface references only. Child modules retain their separate ownership.

# Does not own

This facade does not own actual identity records, personal information, credential processing, permission or legal decisions, active configuration, operations or runtime behavior, and never duplicates child functionality or external owner components.

# Invariants

- Legal-form, jurisdiction, source registration evidence and status descriptors remain independent, not a legal determination.
- A facade's documented surface consists of the exact named child references above; no extra member is inferred, and closed coverage is documentary only.
- Child evidence/status remains independently attributable by scope and edition.

# Integration

```text
domain identity synthetic typed-descriptor consumer or producer
    ↓
subjects/legal_entity documentary facade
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

Proposed facade-closure case `ID142-FACADE-8223` — NotRun: Mock entity E1 registration descriptor present, legal-status report Unknown. No legal status inferred. Documentary direct-child path presence was separately checked for the above list; proposed semantic acceptance/runtime tests remain NotRun.
