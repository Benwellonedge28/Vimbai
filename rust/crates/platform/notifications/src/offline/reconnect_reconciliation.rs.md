<!-- Offline / reconnect reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns the reconnect reconciliation contract for Notifications `offline`. The planned target `src/offline/reconnect_reconciliation.rs` appears in the [pinned master](../../NOTIFICATIONS-DESIGN.md) at source line 2273.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider. No protected effect is executed here.

# Invariants

Separate source event, content render, permission, durable delivery intent and requested dispatch. Require individualized delivery state for fanout and recheck scope on offline resume. Candidate text and simulations cannot send communications. Qualify authorized reconnect reconciliation at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data. A local history or preference record is not authorization to queue, route, send, receive, or resume any message.

# Integration

~~~text
approved outgoing communication description
   ↓
Offline / reconnect reconciliation
   ↓
authorized notification candidate and deferred handoff
~~~

# Scalability

No semantic limit is imposed on eligible reconnect reconciliation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InputIncomplete`, `SourceScopeMismatch`, `AuthorityRevoked`, `IntentUncommitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `PayloadEdition`, `OriginRef`, `IntentId`, `Scope`, `ChannelPlan`, `RecipientRef`, `ApprovalReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/offline/reconnect_reconciliation.rs, use an isolated fixture for this contract: Qualify authorized reconnect reconciliation at a stable snapshot and evidence cutoff; cancelled/incomplete traversal cannot prove complete data. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
