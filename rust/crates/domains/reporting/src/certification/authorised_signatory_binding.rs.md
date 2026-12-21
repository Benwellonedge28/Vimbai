<!-- Reporting authorised signatory binding contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the authorised signatory binding contract for Reporting `certification`. The planned target `src/certification/authorised_signatory_binding.rs` appears in the pinned master at source line 2348.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no external publication or dispatch, physical control, credit decision, or financial effect.

# Invariants

Generated, reviewed, approved, issued and distributed are independent states. A material change creates a new edition and approval. Issued history stays immutable with qualified correction references; verification is scoped. Carry authorised signatory binding with the exact qualified certification record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
qualified report edition, review and approval
   ↓
Reporting authorised signatory binding contract
   ↓
issued edition and qualified audience
~~~

# Scalability

No semantic limit is imposed on eligible authorised signatory binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `AudienceMismatch`, `IssueDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `ApprovalReceipt`, `RequiredReview`, `PolicyEdition`, `Audience`, `PublicationReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Approve R1, change its content and attempt to issue R2. R1 cannot authorize R2 and remains readable unchanged to its permitted audience. Verify the authorised signatory binding result tracks its own scoped evidence; an unavailable owner result stays unresolved.
