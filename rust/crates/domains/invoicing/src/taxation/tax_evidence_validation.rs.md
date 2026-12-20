<!-- Tax Evidence Validation evidence shape; planned design only, no implementation claimed. -->

# Ownership

This file owns the tax evidence validation contract for Invoicing `taxation`. The pinned owner design declares `src/taxation/tax_evidence_validation.rs` at line 1379.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Tax evidence validation carries original owner, scoped subject and source revision; independently distinguish incomplete coverage and qualified evidence.

# Integration

~~~text
approved price, discount, terms and Taxation evidence
   ↓
Tax Evidence Validation evidence shape
   ↓
exact invoice pricing and corrections
~~~

# Scalability

No semantic limit is imposed on eligible tax evidence validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice. Independently at this leaf, exercise the declared output fields: Under an explicit scale of six, use exact 12.340001 at the first PriceEdition and 12.340002 at the second. A version-qualified read retains the first ExactAmount; never use rounded equality to merge those records. Observe no owner write.
