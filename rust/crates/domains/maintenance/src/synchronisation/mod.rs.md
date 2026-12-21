<!-- Src Synchronisation interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `authority_receipt_exchange.rs`, `component_change_exchange.rs`, `condition_observation_exchange.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `dependency_tracking.rs`, `equipment_revision_exchange.rs`, `execution_evidence_exchange.rs`, `inspection_exchange.rs`, `meter_observation_exchange.rs`, `verification.rs`. The pinned owner design declares `src/synchronisation/mod.rs` at line 2994.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Transport success or offline copy does not release assets or issue alerts to unauthorized recipients. Compliance completion requires its own evidence; preserve local pending changes. Expose the mapped local interfaces: `authority_receipt_exchange.rs`, `component_change_exchange.rs`, `condition_observation_exchange.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `dependency_tracking.rs`, `equipment_revision_exchange.rs`, `execution_evidence_exchange.rs`, `inspection_exchange.rs`, `maintenance_operation_exchange.rs`, `meter_observation_exchange.rs`, `verification.rs`, `work_order_exchange.rs`. Loading a module does not activate permissions or change durable state. Verify the declared composition of these previously qualified child contracts: `authority_receipt_exchange.rs`, `component_change_exchange.rs`, `condition_observation_exchange.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `dependency_tracking.rs`, `equipment_revision_exchange.rs`, `execution_evidence_exchange.rs`, `inspection_exchange.rs`, `meter_observation_exchange.rs`, `verification.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
verified work stage and explicit access
   ↓
Src Synchronisation interface composition
   ↓
authorized maintenance handoffs and notifications
~~~

# Scalability

No semantic limit is imposed on eligible synchronisation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `PostingUnknown`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `asset_scope`, `event_id`, `approval_ref`, `owner_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Offline technician records a draft inspection marked pending. Reconnection without current approval preserves draft and produces no owner release or Ledger Services effect. For this module, compare closure over `authority_receipt_exchange.rs`, `component_change_exchange.rs`, `condition_observation_exchange.rs`, `conflict_classification.rs`, `conflict_resolution.rs`, `dependency_tracking.rs`, `equipment_revision_exchange.rs`, `execution_evidence_exchange.rs`, `inspection_exchange.rs`, `meter_observation_exchange.rs`, `verification.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
