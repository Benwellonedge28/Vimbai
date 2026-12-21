<!-- Src Publication Lifecycle interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `publication_history.rs`, `review_release.rs`, `superseded_release.rs`. The pinned owner design declares `src/publication/lifecycle/mod.rs` at line 1996.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Generated, reviewed, approved, issued and distributed are independent states. A material change creates a new edition and approval. Issued history stays immutable with qualified correction references; verification is scoped. Expose only declared child interfaces: `approved_release.rs`, `draft_release.rs`, `publication_history.rs`, `published_release.rs`, `review_release.rs`, `superseded_release.rs`, `withdrawn_release.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `publication_history.rs`, `review_release.rs`, `superseded_release.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
qualified report edition, review and approval
   ↓
Src Publication Lifecycle interface composition
   ↓
issued edition and qualified audience
~~~

# Scalability

No semantic limit is imposed on eligible publication / lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalStale`, `AudienceMismatch`, `IssueDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ReportId`, `Edition`, `ApprovalReceipt`, `RequiredReview`, `PolicyEdition`, `Audience`, `PublicationReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Approve R1, change its content and attempt to issue R2. R1 cannot authorize R2 and remains readable unchanged to its permitted audience. For this module, compare closure over `publication_history.rs`, `review_release.rs`, `superseded_release.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
