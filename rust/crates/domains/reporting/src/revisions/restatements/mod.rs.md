<!-- Src Revisions Restatements module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named restatements module interfaces, including `accounting_restatement_binding.rs`, `comparative_restatement.rs`, `restatement_approval.rs`, `restatement_disclosure.rs`, `restatement_request.rs`. The pinned owner design declares `src/revisions/restatements/mod.rs` at line 2381.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Generated, reviewed, approved, issued and distributed are independent states. A material change creates a new edition and approval. Issued history stays immutable with qualified correction references; verification is scoped. Expose only declared child interfaces: `accounting_restatement_binding.rs`, `comparative_restatement.rs`, `restatement_approval.rs`, `restatement_disclosure.rs`, `restatement_request.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `accounting_restatement_binding.rs`, `comparative_restatement.rs`, `restatement_approval.rs`, `restatement_disclosure.rs`, `restatement_request.rs`. Importing the group dispatches no work.

# Integration

~~~text
qualified report edition, review and approval
   ↓
Src Revisions Restatements module boundary
   ↓
issued edition and qualified audience
~~~

# Scalability

No semantic limit is imposed on eligible revisions / restatements module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `AudienceMismatch`, `IssueDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `ApprovalReceipt`, `RequiredReview`, `PolicyEdition`, `Audience`, `PublicationReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve R1, change its content and attempt to issue R2. R1 cannot authorize R2 and remains readable unchanged to its permitted audience. In a synthetic composition fixture, import each previously qualified child (`accounting_restatement_binding.rs`, `comparative_restatement.rs`, `restatement_approval.rs`, `restatement_disclosure.rs`, `restatement_request.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
