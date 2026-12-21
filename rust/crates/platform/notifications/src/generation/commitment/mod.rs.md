# Ownership

This file owns the generation / commitment module surface contract for Notifications `generation/commitment`. The planned target `src/generation/commitment/mod.rs` appears in the [pinned master](../../../NOTIFICATIONS-DESIGN.md) at pinned source line 637.

# Does not own

This file does not own report approval or issuance, Accounting, ledger posting, actual business decisions, recipient permissions, or delivery claims not backed by the qualified provider.

# Invariants

Separate source event, content render, permission, durable delivery intent and requested dispatch. Require individualized delivery state for fanout and recheck scope on offline resume. Candidate text and simulations cannot send communications. Expose only declared child interfaces: `delivery_intent_commitment.rs`, `generation_receipt.rs`, `generation_reconciliation.rs`, `notification_commitment.rs`, `recipient_copy_commitment.rs`. Import does not render, publish, transmit or grant access.

An inbox commitment confirms only the qualified inbox copy and not provider delivery or business action.

# Integration

```text
approved outgoing communication description
   ↓
generation / commitment module surface
   ↓
authorized notification candidate and deferred handoff
```

Require qualified audience, exact owner evidence and stable edition; policy authorization, provider acknowledgments and durable outcome are separate states.

# Scalability

No semantic limit is imposed on eligible generation / commitment module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InputIncomplete`, `SourceScopeMismatch`, `AuthorityRevoked`, `IntentUncommitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `NotificationId`, `PayloadEdition`, `OriginRef`, `IntentId`, `Scope`, `ChannelPlan`, `RecipientRef`, `ApprovalReceipt`, `Status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): A saved copy R produces durable local evidence; absent external receipt keeps provider delivery unknown.

Original acceptance context: Apply [Q](../../../NOTIFICATIONS-ACCEPTANCE-155.md#q) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
