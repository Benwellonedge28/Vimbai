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

---

## Reassessment status contract

> Merged from `src/lifecycle/reassessment.rs`, which the earlier identity design planned. The governing design plans this module root instead, and Rust allows only one, so this file carries both contracts.

## Ownership

This file owns the design of reassessment status distinction at the exact planned owner-local path `src/lifecycle/reassessment.rs`. Documentary source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 4816. This is an abstract record-reference/evidence interface specification; it does not implement operations.

## Does not own

The actual authoritative component owns decisions and effects. This document does not own authentication mechanisms, credential handling, authorization, protected information, legal decisions, financial transactions, data movement or executable workflows. No permissions or governing authority follow from a metadata reference.

## Invariants

- A reassessment required label is not completed reassessment or a favorable assurance decision.
- The cited owner and document edition remain attributable.
- Documentary readiness and operationally verified behavior remain distinct.

## Integration

```text
synthetic owner-attributed reassessment status distinction description
    ↓
reassessment abstract reference contract
    ↓
design verification reviewer
```

This is an interface boundary design, not an operational procedure.

## Scalability

No semantic limit is imposed on reassessment status descriptions. Resource limits and execution belong to the owning implementation, not these documentary labels.

## Determinism

Equivalent synthetic descriptions retain the same meaning for an identical scope, edition and attribution. Different labels, absent evidence and unverified states remain observable and must not be collapsed into success.

## Resource safety

Use invented, inert labels only, with no credentials, personal records, live endpoints or protected resources. This specification neither stores nor mutates real data.

## Errors

Missing reference attribution, unmatched editions or absent result evidence remain distinct unresolved, Blocked, Failed or NotRun documentary states. They cannot establish actual authorization, commitment or completion.

## Serialization

Proposed descriptive metadata: record ref, described reassessment status and owner ref. These describe abstract interface evidence, not wire or storage mechanisms, secrets or production records.

## Testing

Proposed synthetic case `ID140-7883` — NotRun: Mock E1 marked reassessment required and E2 labeled reviewed differ; no favorable result is inferred for E1. The case qualifies this documentary interface distinction only; no actual identity behavior is verified.
