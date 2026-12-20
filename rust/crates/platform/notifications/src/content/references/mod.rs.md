<!-- Src Content References module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named references module interfaces, including `alert_reference.rs`, `attachment_reference.rs`, `document_reference.rs`, `financial_reference.rs`, `workflow_reference.rs`. The pinned owner design declares `src/content/references/mod.rs` at line 914.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate source event, content render, permission, durable delivery intent and requested dispatch. Require individualized delivery state for fanout and recheck scope on offline resume. Candidate text and simulations cannot send communications. Expose only declared child interfaces: `alert_reference.rs`, `attachment_reference.rs`, `document_reference.rs`, `financial_reference.rs`, `resource_reference.rs`, `workflow_reference.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `alert_reference.rs`, `attachment_reference.rs`, `document_reference.rs`, `financial_reference.rs`, `workflow_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved outgoing communication description
   ↓
Src Content References module boundary
   ↓
authorized notification candidate and deferred handoff
~~~

# Scalability

No semantic limit is imposed on eligible content / references module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InputIncomplete`, `SourceScopeMismatch`, `AuthorityRevoked`, `IntentUncommitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `PayloadEdition`, `OriginRef`, `IntentId`, `Scope`, `ChannelPlan`, `RecipientRef`, `ApprovalReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fanout names three users; after qualifying all, one revocation before actual effect leaves two eligible and one blocked. Do not infer any delivery from generation. In a synthetic composition fixture, import each previously qualified child (`alert_reference.rs`, `attachment_reference.rs`, `document_reference.rs`, `financial_reference.rs`, `workflow_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
