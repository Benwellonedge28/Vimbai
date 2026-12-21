<!-- Withholding Binding evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the withholding binding contract for Invoicing `taxation`. The pinned owner design declares `src/taxation/withholding_binding.rs` at line 1375.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Carry withholding binding with the exact named taxation record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
approved price, discount, terms and Taxation evidence
   ↓
Withholding Binding evidence boundary
   ↓
exact invoice pricing and corrections
~~~

# Scalability

No semantic limit is imposed on eligible withholding binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice. At the withholding binding boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: Carry withholding binding with the exact named taxation record, original scope and owner status. Compare the independent source result, not an inferred write.
