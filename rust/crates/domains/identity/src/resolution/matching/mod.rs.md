# Ownership

This file owns the descriptive facade for match-candidate kind, context and confidence observations. Exact revised architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 963; source master byte-checked f92f21c. Its direct child design contracts are complete in the composed documentary preview:

- `exact_identifier.rs.md`: `rust/crates/domains/identity/src/resolution/matching/exact_identifier.rs.md`
- `attribute_matching.rs.md`: `rust/crates/domains/identity/src/resolution/matching/attribute_matching.rs.md`
- `name_matching_binding.rs.md`: `rust/crates/domains/identity/src/resolution/matching/name_matching_binding.rs.md`
- `contextual_matching.rs.md`: `rust/crates/domains/identity/src/resolution/matching/contextual_matching.rs.md`
- `candidate_generation.rs.md`: `rust/crates/domains/identity/src/resolution/matching/candidate_generation.rs.md`
- `confidence.rs.md`: `rust/crates/domains/identity/src/resolution/matching/confidence.rs.md`

This facade composes child interface references only. Child modules retain their separate ownership.

# Does not own

This facade does not own actual identity records, personal information, credential processing, permission or legal decisions, active configuration, operations or runtime behavior, and never duplicates child functionality or external owner components.

# Invariants

- Match evidence and confidence label never automatically establish same subject; candidate generation/identity matching procedures are not implemented here.
- A facade's documented surface consists of the exact named child references above; no extra member is inferred, and closed coverage is documentary only.
- Child evidence/status remains independently attributable by scope and edition.

# Integration

```text
domain identity synthetic typed-descriptor consumer or producer
    ↓
resolution/matching documentary facade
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

Proposed facade-closure case `ID142-FACADE-8147` — NotRun: Mock candidates C1,C2 share title, confidence NotRun. No person equality or consolidation. Documentary direct-child path presence was separately checked for the above list; proposed semantic acceptance/runtime tests remain NotRun.
