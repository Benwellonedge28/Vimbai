<!-- Pricing / override approval; planned design only, no implementation claimed. -->

# Ownership

This file owns the override approval contract for Invoicing `pricing/governance`. The planned target `src/pricing/governance/override_approval.rs` appears in the [pinned master](../../../INVOICING-DESIGN.md) at source line 756.

# Does not own

This file does not own receipt execution, custody, issuing regulatory determinations, Taxation methodology, Accounting recognition, Ledger posting or access grants. No protected action is initiated by this companion.

# Invariants

Pin approved price, discount order, tax policy and rounding basis per edition. Preserve exact arithmetic via owners and explicit residuals. Missing tax or currency evidence blocks qualified issuance rather than falling back to a rate. Qualify override approval against current grant and approved purpose. Denied scopes expose no credentials, protected merchant/party information or existence signals. A candidate invoice, qualified issuance, verified application and a durable posting receipt are separate evidence states. No settlement or external dispatch here.

# Integration

~~~text
approved price, discount, terms and Taxation evidence
   ↓
Pricing / override approval
   ↓
exact invoice pricing and corrections
~~~

# Scalability

No semantic limit is imposed on eligible override approval work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PriceUnavailable`, `TaxBasisUnknown`, `PrecisionUnsupported`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `PriceEdition`, `RuleOrder`, `LineId`, `Unit`, `Currency`, `ExactAmount`, `TaxBasis`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Qualify override approval against current grant and approved purpose. The latter must retain prior qualified state and cannot grant authority. Change the reviewed payload revision alone; a stale qualification does not issue, apply, settle or post anything.
