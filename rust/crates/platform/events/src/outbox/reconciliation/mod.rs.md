<!-- Src Outbox Reconciliation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `duplicate_dispatch.rs`, `missing_publication.rs`, `outbox_reconciliation.rs`, `uncertain_dispatch.rs`. The pinned owner design declares `src/outbox/reconciliation/mod.rs` at line 762.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Bind accepted event append and required dispatch intent to a qualified persistence guarantee. Sequence is per promised partition/scope, not globally inferred from timestamps. Never treat broker relay success as authoritative record or reuse missing sequence numbers silently. Expose only declared child interfaces: `duplicate_dispatch.rs`, `missing_publication.rs`, `outbox_reconciliation.rs`, `uncertain_dispatch.rs`. Import does not render, publish, transmit or grant access. Verify the declared composition of these previously qualified child contracts: `duplicate_dispatch.rs`, `missing_publication.rs`, `outbox_reconciliation.rs`, `uncertain_dispatch.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved scoped publish operation and storage owner
   ↓
Src Outbox Reconciliation interface composition
   ↓
durable event and dispatch coordination
~~~

# Scalability

No semantic limit is imposed on eligible outbox / reconciliation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DurabilityUnproven`, `SequenceGap`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `EventId`, `Scope`, `Partition`, `Sequence`, `StoreCommit`, `OutboxRef`, `Cursor`, `Watermark`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Commit an event and lose the publish reply before relay. Read by original identity to recover one event and its pending dispatch. No duplicate publication; a broker outage is separate from durable acceptance. For this module, compare closure over `duplicate_dispatch.rs`, `missing_publication.rs`, `outbox_reconciliation.rs`, `uncertain_dispatch.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
