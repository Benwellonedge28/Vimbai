<!-- Equity transaction cost binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the transaction cost binding contract for Equity `accounting_integration`. The planned target `src/accounting_integration/transaction_cost_binding.rs` appears in the pinned master at source line 1190.

# Does not own

This file does not own legal rulings, Book grants, payment execution, Accounting recognition, ledger posting or custody; no external dispatch, physical control, or financial effect.

# Invariants

Financial recognition and tax determinations remain separately owned and require evidence. Reports preserve cutoff and do not turn proposed or legacy states into verified values. For transaction cost binding, bind the accounting integration record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

# Integration

~~~text
verified register facts and scoped review
   ↓
Equity transaction cost binding contract
   ↓
Accounting, Ledger Services receipt lookup and authorized views
~~~

# Scalability

No semantic limit is imposed on eligible transaction cost binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PostingUnknown`, `PolicyUnqualified`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `register_event_ref`, `recognition_ref`, `posting_receipt_ref`, `report_revision`, `scope_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A dividend declaration appears in an approved report, but the posting receipt is unresolved. The report must not label it posted or settled. Verify the transaction cost binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
