<!-- Src Content Formats module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named formats module interfaces, including `accessibility_content.rs`, `compact_content.rs`, `html_binding.rs`, `plain_text.rs`, `rich_text.rs`, `structured_content.rs`. The pinned owner design declares `src/content/formats/mod.rs` at line 896.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate source event, content render, permission, durable delivery intent and requested dispatch. Require individualized delivery state for fanout and recheck scope on offline resume. Candidate text and simulations cannot send communications. Expose only declared child interfaces: `accessibility_content.rs`, `compact_content.rs`, `html_binding.rs`, `plain_text.rs`, `rich_text.rs`, `structured_content.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `accessibility_content.rs`, `compact_content.rs`, `html_binding.rs`, `plain_text.rs`, `rich_text.rs`, `structured_content.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved outgoing communication description
   ↓
Src Content Formats module boundary
   ↓
authorized notification candidate and deferred handoff
~~~

# Scalability

No semantic limit is imposed on eligible content / formats module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InputIncomplete`, `SourceScopeMismatch`, `AuthorityRevoked`, `IntentUncommitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `PayloadEdition`, `OriginRef`, `IntentId`, `Scope`, `ChannelPlan`, `RecipientRef`, `ApprovalReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fanout names three users; after qualifying all, one revocation before actual effect leaves two eligible and one blocked. Do not infer any delivery from generation. In a synthetic composition fixture, import each previously qualified child (`accessibility_content.rs`, `compact_content.rs`, `html_binding.rs`, `plain_text.rs`, `rich_text.rs`, `structured_content.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
