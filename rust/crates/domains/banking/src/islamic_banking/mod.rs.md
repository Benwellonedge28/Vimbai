# Ownership

This file owns the islamic banking module surface contract for Banking `islamic_banking`. The planned target `src/islamic_banking/mod.rs` appears in the [pinned master](../../BANKING-DESIGN.md) at source line 1985.


Exact planned placement: [pinned master](../../BANKING-DESIGN.md) at source line 1985; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Read and record only evidence; initiation, custody, execution and legally binding orders are out of scope. Distinguish authorization, instruction, clearing, booked, reversal and externally verified settlement. FX needs qualified direction and source; initial amount cannot prove conversion. Expose declared child interfaces: `financing_settlement_observation.rs`, `ijara_reference.rs`, `islamic_banking_reconciliation.rs`, `islamic_banking_relationship.rs`, `mudarabah_reference.rs`, `murabaha_reference.rs`, `musharakah_reference.rs`, `profit_distribution_observation.rs`, `qard_reference.rs`, `sharia_product_reference.rs`, `wadiah_reference.rs`. Import is inert and cannot approve or move money.

Reconciliation rule: Keep product reference, relationship history and observed profit distribution as separate record kinds, not conclusions about legal or religious qualification.

# Integration

```text
authorized observations from bank/payment sources
   ↓
islamic banking module surface
   ↓
settlement evidence and review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible islamic banking module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `QuoteMissing`, `SourceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `SourceRef`, `InstrumentId`, `OperationId`, `Amount`, `Currency`, `Direction`, `ValueDate`, `SettlementRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific acceptance (NotRun): Two synthetic product reference revisions share relationship R; attached distribution observation retains its originating revision and does not authorize another effect.

Apply [F](../../BANKING-ACCEPTANCE-157.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
