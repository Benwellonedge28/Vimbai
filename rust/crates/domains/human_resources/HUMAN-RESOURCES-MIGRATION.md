# Ownership

This file owns crate-root migration obligation to preserve personnel record identities, role/assignment scope, effective dates, historical source limitations and revision lineage. Exact location `rust/crates/domains/human_resources/HUMAN-RESOURCES-MIGRATION.md` is specified in `rust/crates/domains/human_resources/HUMAN-RESOURCES-DESIGN.md` line 331. This is a design-only contract; Human Resources owns documentary employment and assignment record administration. Domain Identity owns economic subject identity; Tenancy and Access Control own membership and permissions; Payroll owns remuneration and Accounting/Ledger owners control financial effects. No employee evaluations, sensitive personal information or legal determination is part of this contract.

# Does not own

This file does not establish competing authority, grant permissions, evaluate actual confidential records, create runtime behavior, or assert legal, industrial, security or financial effects. Existing approved owner contracts remain authoritative.

# Invariants

- Synthetic legacy migration has equal counts but two department assignment endpoints swapped. Required outcome: Migration remains unqualified, original history readable, no identity or payroll assertion strengthened.
- Preserve scoped identities, source version information and unresolved result/status separately from claimed effects.
- A reference alone is not proof of a decision, physical outcome or durable commitment.

# Integration

```text
qualified administrative record references and owner evidence
    ↓
domains/human_resources/HUMAN-RESOURCES-MIGRATION.md
    ↓
human_resources administrative consumer
```

Only documented owner references cross this boundary. Corrections supplement history; no implied authorization or downstream commitment.

# Scalability

No semantic limit is imposed on legitimate record and requirement sets for crate-root migration obligation to preserve personnel record identities, role/assignment scope, effective dates, historical source limitations and revision lineage. Use bounded work and record incomplete continuation explicitly; no silent truncation or ownership changes.

# Determinism

Pin source identity, scope, original record or request revision and evidence status. Given the same inputs, return the same documentary disposition. New source revisions cannot rewrite earlier evidence.

# Resource safety

Use safe Rust, checked canonical Common types for applicable data, configurable work budgets and scoped synthetic fixtures. No external authority call, protected personal data, machinery operation or real economic transaction is required by this design.

# Errors

Distinguish unknown evidence, incompatible scope, conflicting revision, unsupported edition and exhausted budget. Do not reinterpret an unresolved result as success, permission or accepted economic outcome.

# Serialization

Preserve typed source identity, original revision, scope, recorded/effective times where supplied and explicit unavailable status. Use existing approved wire/storage contracts; no competing serializer, raw confidential content or implied qualification.

# Testing

Proposed EXT139-7089 (NotRun). Fixture: Synthetic legacy migration has equal counts but two department assignment endpoints swapped. Expected: Migration remains unqualified, original history readable, no identity or payroll assertion strengthened. Evaluate documented scoped identities and source states, not only counts or display labels. No runtime execution is asserted.
