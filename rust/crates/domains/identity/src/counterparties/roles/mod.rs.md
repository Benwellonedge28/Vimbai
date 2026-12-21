# Ownership

This file owns the descriptive facade for counterparty role reference-family composition. Exact revised architecture: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 908; source master byte-checked f92f21c. Its direct child design contracts are complete in the composed documentary preview:

- `customer.rs.md`: `rust/crates/domains/identity/src/counterparties/roles/customer.rs.md`
- `supplier.rs.md`: `rust/crates/domains/identity/src/counterparties/roles/supplier.rs.md`
- `employee.rs.md`: `rust/crates/domains/identity/src/counterparties/roles/employee.rs.md`
- `lender.rs.md`: `rust/crates/domains/identity/src/counterparties/roles/lender.rs.md`
- `borrower.rs.md`: `rust/crates/domains/identity/src/counterparties/roles/borrower.rs.md`
- `investor.rs.md`: `rust/crates/domains/identity/src/counterparties/roles/investor.rs.md`
- `donor.rs.md`: `rust/crates/domains/identity/src/counterparties/roles/donor.rs.md`
- `beneficiary.rs.md`: `rust/crates/domains/identity/src/counterparties/roles/beneficiary.rs.md`
- `institutional_participant.rs.md`: `rust/crates/domains/identity/src/counterparties/roles/institutional_participant.rs.md`

This facade composes child interface references only. Child modules retain their separate ownership.

# Does not own

This facade does not own actual identity records, personal information, credential processing, permission or legal decisions, active configuration, operations or runtime behavior, and never duplicates child functionality or external owner components.

# Invariants

- Customer, supplier, employee, lender, borrower, investor, donor, beneficiary and institutional participant are independent role descriptors, not rights or financial effects.
- A facade's documented surface consists of the exact named child references above; no extra member is inferred, and closed coverage is documentary only.
- Child evidence/status remains independently attributable by scope and edition.

# Integration

```text
domain identity synthetic typed-descriptor consumer or producer
    ↓
counterparties/roles documentary facade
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

Proposed facade-closure case `ID142-FACADE-7394` — NotRun: Mock participant P1 serves supplier and borrower contexts; the two role references are independently scoped and never inferred from each other. Documentary direct-child path presence was separately checked for the above list; proposed semantic acceptance/runtime tests remain NotRun.
