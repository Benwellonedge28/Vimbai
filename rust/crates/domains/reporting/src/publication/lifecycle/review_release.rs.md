<!-- Reporting review release contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the review release contract for Reporting `publication/lifecycle`. The planned target `src/publication/lifecycle/review_release.rs` appears in the pinned master at source line 1998.

# Does not own

This file does not own source mutations, Accounting recognition, Ledger posting, settlement, provider delivery, access grants, document engine or pure mathematics; no actions or permissions are applied by this read model; no external dispatch, physical control, or financial effect.

# Invariants

Generated, reviewed, approved, issued and distributed are independent states. A material change creates a new edition and approval. Issued history stays immutable with qualified correction references; verification is scoped. Carry review release with the exact qualified publication / lifecycle record. Do not infer another scope, source revision or owner outcome.

# Integration

~~~text
qualified report edition, review and approval
   ↓
Reporting review release contract
   ↓
issued edition and qualified audience
~~~

# Scalability

No semantic limit is imposed on eligible review release work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `AudienceMismatch`, `IssueDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `ApprovalReceipt`, `RequiredReview`, `PolicyEdition`, `Audience`, `PublicationReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Approve R1, change its content and attempt to issue R2. R1 cannot authorize R2 and remains readable unchanged to its permitted audience. Verify the review release result tracks its own scoped evidence; an unavailable owner result stays unresolved.
