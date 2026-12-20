<!-- Src Planning module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named planning module interfaces, including `channel_plan.rs`, `delivery_cost_binding.rs`, `plan_receipt.rs`, `planning_context.rs`, `planning_policy.rs`, `preference_plan.rs`, `schedule_plan.rs`. The pinned owner design declares `src/planning/mod.rs` at line 1240.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Separate source event, content render, permission, durable delivery intent and requested dispatch. Require individualized delivery state for fanout and recheck scope on offline resume. Candidate text and simulations cannot send communications. Expose only declared child interfaces: `channel_plan.rs`, `delivery_cost_binding.rs`, `delivery_plan.rs`, `fallback_plan.rs`, `plan_receipt.rs`, `plan_validation.rs`, `planning_context.rs`, `planning_policy.rs`, `preference_plan.rs`, `privacy_plan.rs`, `provider_plan.rs`, `recipient_plan.rs`, `schedule_plan.rs`. Import does not render, publish, transmit or grant access. Expose each previously verified child interface only in its declared role: `channel_plan.rs`, `delivery_cost_binding.rs`, `plan_receipt.rs`, `planning_context.rs`, `planning_policy.rs`, `preference_plan.rs`, `schedule_plan.rs`. Importing the group dispatches no work.

# Integration

~~~text
approved outgoing communication description
   ↓
Src Planning module boundary
   ↓
authorized notification candidate and deferred handoff
~~~

# Scalability

No semantic limit is imposed on eligible planning module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InputIncomplete`, `SourceScopeMismatch`, `AuthorityRevoked`, `IntentUncommitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `PayloadEdition`, `OriginRef`, `IntentId`, `Scope`, `ChannelPlan`, `RecipientRef`, `ApprovalReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Fanout names three users; after qualifying all, one revocation before actual effect leaves two eligible and one blocked. Do not infer any delivery from generation. In a synthetic composition fixture, import each previously qualified child (`channel_plan.rs`, `delivery_cost_binding.rs`, `plan_receipt.rs`, `planning_context.rs`, `planning_policy.rs`, `preference_plan.rs`, `schedule_plan.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
