# Ownership

This file owns the relationship / portfolio module surface contract for Banking `relationship/portfolio`. The planned target `src/relationship/portfolio/mod.rs` appears in the [pinned master](../../../BANKING-DESIGN.md) at source line 614.

Exact planned location: [pinned master](../../../BANKING-DESIGN.md) line 614; design only, not implementation or execution evidence.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Bank account identity is scoped to provider, institution, instrument and Book. Keep aliases, historic account revisions and authorized roles separately; matching labels never join accounts. A relationship, identifier or bank connection does not grant permission to move funds or establish compliance. Expose declared child interfaces: `institution_exposure_reference.rs`, `relationship_concentration_reference.rs`, `relationship_portfolio.rs`, `relationship_summary.rs`, `service_inventory.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Portfolio summaries preserve source institution identifiers and individual record provenance without merging by display name. Exact direct child contracts: `institution_exposure_reference.rs`, `relationship_concentration_reference.rs`, `relationship_portfolio.rs`, `relationship_summary.rs`, `service_inventory.rs`. This is a future child design only; the existing flat module remains the sole active implementation until independently reviewed atomic compatibility migration.

# Integration

```text
qualified institution and account evidence
   ↓
relationship / portfolio module surface
   ↓
authorized bank account registry and mapping
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible relationship / portfolio module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AccountAmbiguous`, `ScopeMismatch`, `MappingUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BankId`, `AccountId`, `BookScope`, `ExternalId`, `Revision`, `AccountClass`, `Currency`, `MandateRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two institutions share label X but have distinct IDs and supplied service lists; summary retains both and no inferred eligibility.

Apply [A](../../../BANKING-ACCEPTANCE-157.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
