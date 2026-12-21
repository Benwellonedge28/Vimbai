<!-- Notification Receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns the notification receipt contract for Automation `notifications`. The pinned owner design declares `src/notifications/notification_receipt.rs` at line 1768.

# Does not own

This file does not own Workflow approval graphs, platform grants, arbitrary execution, offensive workflows, external communications, money movement or business owner effects.

# Invariants

Exact scoped payload, current grant and current approved human decision required for protected effects. No implicit delegation from schedule, notification or runtime. A dry-run or planned communication sends nothing. Denial does not leak actor/record existence. Record exact meaning and original owner of notification receipt; plans, delivery acknowledgments and durable owner results are not interchangeable.

# Integration

~~~text
current owned permission and human decision evidence
   ↓
Notification Receipt
   ↓
reviewed scoped action admission
~~~

# Scalability

No semantic limit is imposed on eligible notification receipt work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ApprovalExpired`, `ScopeDenied`, `PayloadChanged`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ApprovalId`, `Scope`, `IntentRevision`, `ActorRef`, `PolicyEdition`, `Expiry`, `ReviewReceipt`, `DisclosureStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A signed-off inert draft has protected data, and recipient grant revokes before dispatch. Block any effect and suppress metadata; R1 approval cannot approve R2. At the notification receipt boundary, verify that record exact meaning and original owner of notification receipt; plans, delivery acknowledgments and durable owner results are not interchangeable. Record unfinished coverage separately.
