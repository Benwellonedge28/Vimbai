<!-- Src Obligations Lifecycle composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src obligations lifecycle module surface and declared child composition, including `obligation_activation.rs`, `obligation_amendment.rs`, `obligation_approval.rs`, `obligation_cancellation.rs`, `obligation_closure.rs`, `obligation_submission.rs`, `obligation_suspension.rs`, `obligation_validation.rs`. The pinned owner design declares `src/obligations/lifecycle/mod.rs` at line 501.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Keep creditor and obligation identity separate from names, payee instructions and source documents. Preserve original signed movement history; use qualified source evidence for open amounts and never infer a payable from dispatch or a purchase order alone. Expose declared child interfaces: `obligation_activation.rs`, `obligation_amendment.rs`, `obligation_approval.rs`, `obligation_cancellation.rs`, `obligation_closure.rs`, `obligation_submission.rs`, `obligation_suspension.rs`, `obligation_validation.rs`. Import is inert and cannot approve or move money. Keep the previously verified interfaces `obligation_activation.rs`, `obligation_amendment.rs`, `obligation_approval.rs`, `obligation_cancellation.rs`, `obligation_closure.rs`, `obligation_submission.rs`, `obligation_suspension.rs`, `obligation_validation.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
qualified supplier, obligation and original document evidence
   ↓
Src Obligations Lifecycle composition boundary
   ↓
scoped open payables and controls
~~~

# Scalability

No semantic limit is imposed on eligible obligations / lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SourceUnqualified`, `ObligationDuplicate`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `CreditorId`, `ObligationId`, `SourceDocumentRef`, `BookScope`, `SourceRevision`, `Currency`, `Amount`, `DueBasis`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A USD 100 accepted supplier bill is one open item. A repeat invoice import does not double it; a same-number bill from another qualified creditor remains distinct. Exercise the composition with the verified neighboring interfaces `obligation_activation.rs`, `obligation_amendment.rs`, `obligation_approval.rs`, `obligation_cancellation.rs`, `obligation_closure.rs`, `obligation_submission.rs`, `obligation_suspension.rs`, `obligation_validation.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
