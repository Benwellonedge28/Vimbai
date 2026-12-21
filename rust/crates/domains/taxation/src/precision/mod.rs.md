# Ownership

This file owns the precision module surface contract for Taxation `precision`. The planned target `src/precision/mod.rs` appears in the [pinned master](../../TAXATION-DESIGN.md) at source line 1028.

Exact planned location: [pinned master](../../TAXATION-DESIGN.md) line 1028; design only, not implementation or execution evidence.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Evaluate approved, versioned rule exercise only, using exact typed bases and declared rounding. Zero rate, exemption, missing rate and out-of-scope are distinct. No arbitrary expression execution or current-rate fallback. A calculation returns a candidate, not filing or payment. Expose mapped local interfaces: `intermediate_precision.rs`, `invoice_rounding.rs`, `line_rounding.rs`, `monetary_binding.rs`, `period_rounding.rs`, `precision_validation.rs`, `quantity_precision.rs`, `rate_precision.rs`, `residual_allocation.rs`, `rounding_policy.rs`, `statutory_rounding.rs`. Importing them does not activate policy or perform an external action.

Reconciliation rule: Precision facade preserves exact source amounts and explicit supplied rounding metadata without conflating observed rounding with legal qualification. Exact direct child contracts: `intermediate_precision.rs`, `invoice_rounding.rs`, `line_rounding.rs`, `monetary_binding.rs`, `period_rounding.rs`, `precision_validation.rs`, `quantity_precision.rs`, `rate_precision.rs`, `residual_allocation.rs`, `rounding_policy.rs`, `statutory_rounding.rs`.

# Integration

```text
qualified monetary and nonmonetary taxable facts and approved rule package
   ↓
precision module surface
   ↓
exact tax determination and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible precision module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RateUnavailable`, `BasisInvalid`, `AmbiguousRule`, `UnsupportedPrecision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FactId`, `TaxBase`, `Unit`, `Currency`, `RateEdition`, `PolicyEdition`, `ExactTax`, `Residual`, `RuleEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Two currency records have distinct unit and policy revision and one residual missing; retain distinct precision metadata.

Apply [B](../../TAXATION-ACCEPTANCE-162.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
