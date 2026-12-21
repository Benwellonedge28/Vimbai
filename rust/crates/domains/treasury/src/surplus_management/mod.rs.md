# Ownership

This file owns the surplus management module surface contract for Treasury `surplus_management`. The planned target `src/surplus_management/mod.rs` appears in the [pinned master](../../TREASURY-DESIGN.md) at source line 633.

# Does not own

This file does not own bank custody or payment execution, qualified source observations, Accounting recognition, Ledger posting, investment trades or regulatory decisions.

# Invariants

Preserve currency and distinguish booked, restricted, independently available and hypothetical cash. Internal movements are plan/records only; no bank instructions or transfer execution. Aggregate lending and group pooling by explicit authority and accounting basis. Expose declared child interfaces: `capital_preservation_requirements.rs`, `investable_cash.rs`, `investment_mandate_reference.rs`, `investment_proposal.rs`, `liquidity_constraints.rs`, `maturity_matching.rs`, `structural_surplus.rs`, `surplus_monitoring.rs`, `temporary_surplus.rs`. Import is inert and cannot approve or move money.

Facade keeps temporary_surplus and structural_surplus distinct, using qualified cash and liquidity_constraints before presenting planning amounts.

# Integration

```text
qualified Banking balances and internal position evidence
   ↓
surplus management module surface
   ↓
Treasury liquidity and planning review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible surplus management module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `RestrictionUnverified`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CashPositionId`, `Scope`, `AccountRef`, `Currency`, `RestrictionRef`, `ExactAmount`, `OwnerReceipt`, `AvailableStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): USD100 qualified available cash and USD50 expected produce at most USD100 present available; expected USD50 remains separately forecast and no investment instruction is generated.

Apply [L](../../TREASURY-ACCEPTANCE-157.md#l) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
