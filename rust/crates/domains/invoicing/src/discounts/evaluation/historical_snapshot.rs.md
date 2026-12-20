<!-- Invoicing historical snapshot contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the historical snapshot contract for Invoicing `discounts/evaluation`. The planned target `src/discounts/evaluation/historical_snapshot.rs` appears in the pinned master at source line 821.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Pin historical snapshot with exact qualified scope, timestamp basis and source edition; a fresh record is never a replacement for independently retained history.

# Integration

~~~text
approved price, discount, terms and Taxation evidence
   ↓
Invoicing historical snapshot contract
   ↓
exact invoice pricing and corrections
~~~

# Scalability

No semantic limit is imposed on eligible historical snapshot work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A qualified price USD 100 minus an approved USD 5 discount yields USD 95 before explicit Taxation calculation. Replacing the price list does not change an already issued invoice. Verify the historical snapshot result tracks its own scoped evidence; an unavailable owner result stays unresolved.
