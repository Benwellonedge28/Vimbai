<!-- Content / html binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the html binding contract for Notifications `content/formats`. The planned target `src/content/formats/html_binding.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at source line 900.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider. No protected effect is executed here.

# Invariants

Separate source event, content render, permission, durable delivery intent and requested dispatch. Require individualized delivery state for fanout and recheck scope on offline resume. Candidate text and simulations cannot send communications. Carry html binding with the exact qualified content / formats record. Do not infer another scope, source revision or owner outcome. A local history or preference record is not authorization to queue, route, send, receive, or resume any message.

# Integration

~~~text
approved outgoing communication description
   ↓
Content / html binding
   ↓
authorized notification candidate and deferred handoff
~~~

# Scalability

No semantic limit is imposed on eligible html binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InputIncomplete`, `SourceScopeMismatch`, `AuthorityRevoked`, `IntentUncommitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `PayloadEdition`, `OriginRef`, `IntentId`, `Scope`, `ChannelPlan`, `RecipientRef`, `ApprovalReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/content/formats/html_binding.rs, use an isolated fixture for this contract: Carry html binding with the exact qualified content / formats record. Keep count and display label equal, swap the single owner ID or edition governed here, and require an explicit incompatibility without coalescing old records.
