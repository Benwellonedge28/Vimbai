# Ownership

This file owns the goals module surface contract for Finance `goals`. The planned target `src/goals/mod.rs` appears in the [pinned master](../../FINANCE-DESIGN.md) at source line 513.

# Does not own

This file does not own authoritative pricing, valuation method engines, Accounting recognition, Ledger Core posting, custody, execution of orders or money movement.

# Invariants

Estimated income does not become spendable cash; reserve existing commitments once and preserve exact currency totals and unavailable evidence. Expose only the mapped local interfaces: `categories/`, `dependency.rs`, `funding/`, `goal.rs`, `goal_registry.rs`, `lifecycle/`, `priority.rs`, `progress/`, `target.rs`, `target_date.rs`. Importing the module makes no provider call and records no financial effect.

Dependencies bind stable goal identifiers rather than labels and must not silently resolve missing goals.

# Integration

```text
qualified cash and obligations plus user assumptions
   ↓
goals module surface
   ↓
scoped planning review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible goals module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnverifiedCash`, `StaleSnapshot`, `CommitmentConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `snapshot_id`, `currency`, `forecast_basis`, `obligation_ref`, `value_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A target depends on goal G2; if G2 is absent, dependency is unresolved even when another goal shares its label.

Apply [F02](../../FINANCE-ACCEPTANCE-166.md#f02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
