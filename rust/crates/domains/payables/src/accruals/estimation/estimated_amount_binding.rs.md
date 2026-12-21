<!-- Accruals / estimated amount binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the estimated amount binding contract for Payables `accruals/estimation`. The planned target `src/accruals/estimation/estimated_amount_binding.rs` appears in the [pinned master](../../../PAYABLES-DESIGN.md) at source line 1093.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants. No protected action is initiated by this companion.

# Invariants

AP evidence is not Accounting recognition; a verified posting receipt is independent of settlement. Accrual estimates must be distinguished from issued bills, with evidenced reversals and match references preventing duplicate liability. For estimated amount binding, preserve exact numeric value, named basis and required currency pair. Unknown, undefined and known zero are different states. Keep submitted, matched, approved and applied evidence distinct; a matching or approval status alone neither moves funds nor posts a ledger effect.

# Integration

~~~text
qualified obligation and independent Accounting/Ledger Services evidence
   ↓
Accruals / estimated amount binding
   ↓
recognized payable and reconciled control account
~~~

# Scalability

No semantic limit is imposed on eligible estimated amount binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnverified`, `ReceiptUnknown`, `DuplicateExposure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceId`, `ObligationId`, `RecognitionPolicy`, `JournalIntentRef`, `PostingReceipt`, `ExactAmount`, `Currency`, `ReconciliationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: For estimated amount binding, preserve exact numeric value, named basis and required currency pair. The latter must retain prior qualified state and cannot grant authority. Replace only the quoted or rule edition and keep the reported amount equal; the new approval cannot be inherited and past issued amounts remain unchanged.
