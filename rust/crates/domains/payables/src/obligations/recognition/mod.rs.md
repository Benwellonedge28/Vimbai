<!-- Src Obligations Recognition composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src obligations recognition module surface and declared child composition, including `accounting_policy_binding.rs`, `committed_recognition.rs`, `recognition_eligibility.rs`, `recognition_request.rs`, `rejected_recognition.rs`, `uncertain_recognition.rs`. The pinned owner design declares `src/obligations/recognition/mod.rs` at line 492.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

AP evidence is not Accounting recognition; a verified posting receipt is independent of settlement. Accrual estimates must be distinguished from issued bills, with evidenced reversals and match references preventing duplicate liability. Expose declared child interfaces: `accounting_policy_binding.rs`, `committed_recognition.rs`, `recognition_eligibility.rs`, `recognition_request.rs`, `rejected_recognition.rs`, `uncertain_recognition.rs`. Import is inert and cannot approve or move money. Keep the previously verified interfaces `accounting_policy_binding.rs`, `committed_recognition.rs`, `recognition_eligibility.rs`, `recognition_request.rs`, `rejected_recognition.rs`, `uncertain_recognition.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified obligation and independent Accounting/Ledger Services evidence
   ↓
Src Obligations Recognition composition boundary
   ↓
recognized payable and reconciled control account
~~~

# Scalability

No semantic limit is imposed on eligible obligations / recognition module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `RecognitionUnverified`, `ReceiptUnknown`, `DuplicateExposure`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `SourceId`, `ObligationId`, `RecognitionPolicy`, `JournalIntentRef`, `PostingReceipt`, `ExactAmount`, `Currency`, `ReconciliationStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Record a USD 100 qualified accrual and receive an invoice matching the same fact. Correlate it before reversal or replacement so the reporting view never counts USD 200 from one obligation. Exercise the composition with the verified neighboring interfaces `accounting_policy_binding.rs`, `committed_recognition.rs`, `recognition_eligibility.rs`, `recognition_request.rs`, `rejected_recognition.rs`, `uncertain_recognition.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
