# Ownership

This file owns the execution receipt contract for Valuation `execution`. The planned target `src/execution/execution_receipt.rs` appears in the [pinned master](../../VALUATION-DESIGN.md) at pinned source line 1031.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Job completion indicates computation, not adoption, recognition, posting or settlement. Bounds and risk assumptions retain their sources; unsupported overrides cannot change a published edition. For execution receipt, bind the execution record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Bind valuation receipts to exact run ID, input snapshot and completion status; a receipt authenticates calculation evidence only, not journal posting or settlement.

# Integration

```text
approved valuation request and isolated model providers
   ↓
execution receipt
   ↓
reviewable valuation evidence and Accounting intake
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible execution receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `ModelIncomplete`, `UnqualifiedOutput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `input_snapshot`, `output_revision`, `review_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Execute base and downside synthetic models yielding USD100 and USD80 and retain separate receipts. A ledger owner with no matching recognition event still has no posting.

Shared acceptance context: Apply [V03](../../VALUATION-ACCEPTANCE-166.md#v03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
