<!-- Ratio Validation scoped contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the ratio validation contract for Partnerships `appropriation/ratios`. The pinned owner design declares `src/appropriation/ratios/ratio_validation.rs` at line 803.

# Does not own

This file does not own Book membership grants, Accounting recognition, ledger posting or transfer of money. It does not issue legal or tax determinations.

# Invariants

Allocation uses closed period scope, approved ratios and explicit residual beneficiary or review policy. Do not overwrite a read source or infer statutory treatment. For ratio validation, pin the applicable basis, exact inputs, denominator and cutoff; reconcile constituent amounts and preserve residual or unresolved basis rather than silently dropping it.

# Integration

~~~text
approved prior-period figures and ratio edition
   ↓
Ratio Validation scoped contract
   ↓
Accounting recognition and partner statements
~~~

# Scalability

No semantic limit is imposed on eligible ratio validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `BasisNotApproved`, `AllocationOutOfBalance`, `JurisdictionUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `period_ref`, `allocation_edition`, `input_receipt_refs`, `residual_rule`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Allocate USD100.01 at equal approved ratios using recorded cent-residual rule: totals equal USD100.01; changing the partner sort order cannot change recipient of the cent. File-specific observation to verify: For ratio validation, pin the applicable basis, exact inputs, denominator and cutoff; reconcile constituent amounts and preserve residual or unresolved basis rather than silently dropping it. Watch the retained prior cut and prove no newly qualified owner outcome from missing evidence.
