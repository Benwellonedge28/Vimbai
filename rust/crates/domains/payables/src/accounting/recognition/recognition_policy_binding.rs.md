<!-- Payables recognition policy binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the recognition policy binding contract for Payables `accounting/recognition`. The planned target `src/accounting/recognition/recognition_policy_binding.rs` appears in the pinned master at source line 1790.

# Does not own

This file does not own supplier funds, payment execution, custody, Banking observations, Accounting recognition, authoritative ledger posting, budget reservations or access grants; no communication, payment execution, credit decision, or financial effect.

# Invariants

AP evidence is not Accounting recognition; a verified posting receipt is independent of settlement. Accrual estimates must be distinguished from issued bills, with evidenced reversals and match references preventing duplicate liability. Carry recognition policy binding with the exact named accounting / recognition record, original scope and owner status. Do not infer commitment, authority or verified cash from a label.

# Integration

~~~text
qualified obligation and independent Accounting/Ledger Services evidence
   ↓
Payables recognition policy binding contract
   ↓
recognized payable and reconciled control account
~~~

# Scalability

No semantic limit is imposed on eligible recognition policy binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnverified`, `ReceiptUnknown`, `DuplicateExposure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceId`, `ObligationId`, `RecognitionPolicy`, `JournalIntentRef`, `PostingReceipt`, `ExactAmount`, `Currency`, `ReconciliationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Record a USD 100 qualified accrual and receive an invoice matching the same fact. Correlate it before reversal or replacement so the reporting view never counts USD 200 from one obligation. Verify the recognition policy binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
