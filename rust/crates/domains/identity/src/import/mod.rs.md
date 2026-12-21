# Ownership

This file owns the descriptive facade for import-description and mapping/result evidence composition. Exact revised architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1809; source master byte-checked f92f21c. Its direct child design contracts are complete in the composed documentary preview:

- `import_request.rs.md`: `rust/crates/domains/identity/src/import/import_request.rs.md`
- `source_mapping.rs.md`: `rust/crates/domains/identity/src/import/source_mapping.rs.md`
- `subject_mapping.rs.md`: `rust/crates/domains/identity/src/import/subject_mapping.rs.md`
- `attribute_mapping.rs.md`: `rust/crates/domains/identity/src/import/attribute_mapping.rs.md`
- `identifier_mapping.rs.md`: `rust/crates/domains/identity/src/import/identifier_mapping.rs.md`
- `evidence_mapping.rs.md`: `rust/crates/domains/identity/src/import/evidence_mapping.rs.md`
- `duplicate_resolution_binding.rs.md`: `rust/crates/domains/identity/src/import/duplicate_resolution_binding.rs.md`
- `validation.rs.md`: `rust/crates/domains/identity/src/import/validation.rs.md`
- `preview.rs.md`: `rust/crates/domains/identity/src/import/preview.rs.md`
- `import_outcome.rs.md`: `rust/crates/domains/identity/src/import/import_outcome.rs.md`
- `reconciliation.rs.md`: `rust/crates/domains/identity/src/import/reconciliation.rs.md`

This facade composes child interface references only. Child modules retain their separate ownership.

# Does not own

This facade does not own actual identity records, personal information, credential processing, permission or legal decisions, active configuration, operations or runtime behavior, and never duplicates child functionality or external owner components.

# Invariants

- Request/preview, source/subject/attribute/identifier/evidence mappings, duplicate-resolution observation, validation, reconciliation and outcome are independently attributed; no actual import or data transfer.
- A facade's documented surface consists of the exact named child references above; no extra member is inferred, and closed coverage is documentary only.
- Child evidence/status remains independently attributable by scope and edition.

# Integration

```text
domain identity synthetic typed-descriptor consumer or producer
    ↓
import documentary facade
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

Proposed facade-closure case `ID142-FACADE-7729` — NotRun: Mock import preview 4 kind descriptors, mapping 3 covered/1 unresolved, validation NotRun, outcome Partial. No execution/verified identity claim. Documentary direct-child path presence was separately checked for the above list; proposed semantic acceptance/runtime tests remain NotRun.
