# Ownership

This file owns the dependency tracking contract for Valuation `execution`. The planned target `src/execution/dependency_tracking.rs` appears in the [pinned master](../../VALUATION-DESIGN.md) at pinned source line 1035.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Job completion indicates computation, not adoption, recognition, posting or settlement. Bounds and risk assumptions retain their sources; unsupported overrides cannot change a published edition. For dependency tracking, bind the execution record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Carry every scoped revision needed to reproduce the valuation and refuse activation if mandatory dependency provenance is incomplete.

# Integration

```text
approved valuation request and isolated model providers
   ↓
dependency tracking
   ↓
reviewable valuation evidence and Accounting intake
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible dependency tracking work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AdjustmentUnapproved`, `ModelIncomplete`, `UnqualifiedOutput`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `input_snapshot`, `output_revision`, `review_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): For model M1 and quote set Q2, update only Q2 to Q3. Historical replay names Q2 and stays unchanged; a new run names Q3 and links a new result.

Shared acceptance context: Apply [V03](../../VALUATION-ACCEPTANCE-166.md#v03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
