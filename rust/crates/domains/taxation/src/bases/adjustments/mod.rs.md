# Ownership

This file owns the bases / adjustments module surface contract for Taxation `bases/adjustments`. The planned target `src/bases/adjustments/mod.rs` appears in the [pinned master](../../../TAXATION-DESIGN.md) at source line 923.

# Does not own

This file does not own tax laws, binding legal interpretation, government acceptance, payment execution, Accounting recognition, Ledger posting or grants. It supplies qualified tax computations and evidence references only.

# Invariants

Evaluate approved, versioned rule exercise only, using exact typed bases and declared rounding. Zero rate, exemption, missing rate and out-of-scope are distinct. No arbitrary expression execution or current-rate fallback. A calculation returns a candidate, not filing or payment. Expose mapped local interfaces: `allowance_adjustment.rs`, `currency_adjustment.rs`, `deduction_adjustment.rs`, `discount_adjustment.rs`, `related_party_adjustment.rs`, `valuation_adjustment.rs`. Importing them does not activate policy or perform an external action.

Each supplied adjustment references its own basis and edition instead of being inferred from a gross figure.

# Integration

```text
qualified monetary and nonmonetary taxable facts and approved rule package
   ↓
bases / adjustments module surface
   ↓
exact tax determination and review
```

Preserve original scoped source and exact evidence; approved policy, observed evidence, regulatory acceptance, payment and posted effects are distinct.

# Scalability

No semantic limit is imposed on eligible bases / adjustments module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RateUnavailable`, `BasisInvalid`, `AmbiguousRule`, `UnsupportedPrecision`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `FactId`, `TaxBase`, `Unit`, `Currency`, `RateEdition`, `PolicyEdition`, `ExactTax`, `Residual`, `RuleEvidence`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Recorded adjustment A references basis B1; querying B2 retains its original amount and marks adjustment inapplicable.

Apply [B](../../../TAXATION-ACCEPTANCE-162.md#b) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
