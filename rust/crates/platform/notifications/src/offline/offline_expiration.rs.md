<!-- Offline / offline expiration; planned design only, no implementation claimed. -->

# Ownership

This file owns the offline expiration contract for Notifications `offline`. The planned target `src/offline/offline_expiration.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2271.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider. No protected effect is executed here.

# Invariants

Separate source event, content render, permission, durable delivery intent and requested dispatch. Require individualized delivery state for fanout and recheck scope on offline resume. Candidate text and simulations cannot send communications. For offline expiration, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history. A local history or preference record is not authorization to queue, route, send, receive, or resume any message.

# Integration

~~~text
approved outgoing communication description
   ↓
Offline / offline expiration
   ↓
authorized notification candidate and deferred handoff
~~~

# Scalability

No semantic limit is imposed on eligible offline expiration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InputIncomplete`, `SourceScopeMismatch`, `AuthorityRevoked`, `IntentUncommitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `PayloadEdition`, `OriginRef`, `IntentId`, `Scope`, `ChannelPlan`, `RecipientRef`, `ApprovalReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/offline/offline_expiration.rs, use an isolated fixture for this contract: For offline expiration, inspect original identity and durable owner record before acting; uncertain status must not create another send or change issued history. Keep the display amount while varying the exact unit, currency or commercial version applicable to this file; reject unintended coercion and leave prior scope unchanged.
