# Ownership

This file owns the descriptive facade for scope composition for changed evidence/assurance/authority/registration/attributes and conflicting evidence triggers. Exact revised architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 1454; source master byte-checked f92f21c. Its direct child design contracts are complete in the composed documentary preview:

- `evidence_expiry.rs.md`: `rust/crates/domains/identity/src/lifecycle/reassessment/evidence_expiry.rs.md`
- `assurance_expiry.rs.md`: `rust/crates/domains/identity/src/lifecycle/reassessment/assurance_expiry.rs.md`
- `authority_status_change.rs.md`: `rust/crates/domains/identity/src/lifecycle/reassessment/authority_status_change.rs.md`
- `registration_status_change.rs.md`: `rust/crates/domains/identity/src/lifecycle/reassessment/registration_status_change.rs.md`
- `attribute_change.rs.md`: `rust/crates/domains/identity/src/lifecycle/reassessment/attribute_change.rs.md`
- `conflicting_evidence.rs.md`: `rust/crates/domains/identity/src/lifecycle/reassessment/conflicting_evidence.rs.md`
- `reassessment_trigger.rs.md`: `rust/crates/domains/identity/src/lifecycle/reassessment/reassessment_trigger.rs.md`

This facade composes child interface references only. Child modules retain their separate ownership.

> **Module root.** This target and `src/lifecycle/reassessment.rs` cannot both exist. See the [companion contract](../reassessment.rs.md) before creating either.

# Does not own

This facade does not own actual identity records, personal information, credential processing, permission or legal decisions, active configuration, operations or runtime behavior, and never duplicates child functionality or external owner components.

# Invariants

- Reassessment triggers never certify completion; historical results remain attributable to their original edition and claims.
- A facade's documented surface consists of the exact named child references above; no extra member is inferred, and closed coverage is documentary only.
- Child evidence/status remains independently attributable by scope and edition.

# Integration

```text
domain identity synthetic typed-descriptor consumer or producer
    ↓
lifecycle/reassessment documentary facade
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

Proposed facade-closure case `ID142-FACADE-7889` — NotRun: Mock evidence expiry trigger and attribute-change trigger both occur; reassessment Pending, not verified. Documentary direct-child path presence was separately checked for the above list; proposed semantic acceptance/runtime tests remain NotRun.
