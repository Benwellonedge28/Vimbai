<!-- Src Maintenance interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `capacity_reconciliation.rs`, `maintenance_receipt.rs`. The pinned owner design declares `src/maintenance/mod.rs` at line 2350.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Operational counts and synthetic tests do not qualify business decisions. Preserve clear outcome categories without retaining private values or making diagnostics authoritative. Expose the mapped local interfaces: `capacity_reconciliation.rs`, `counter_maintenance.rs`, `dependency_index_cleanup.rs`, `expired_entry_cleanup.rs`, `integrity_scan.rs`, `maintenance_checkpoint.rs`, `maintenance_policy.rs`, `maintenance_receipt.rs`, `obsolete_generation_cleanup.rs`, `orphaned_entry_cleanup.rs`. Importing the module performs no cache population, authoritative write or reference activation. Verify the declared composition of these previously qualified child contracts: `capacity_reconciliation.rs`, `maintenance_receipt.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
redacted counters and scoped operational decisions
   ↓
Src Maintenance interface composition
   ↓
authorized admins and controlled diagnostics
~~~

# Scalability

No semantic limit is imposed on eligible maintenance module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TelemetryIncomplete`, `PrivacyDenied`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `metric_scope`, `sample_window`, `policy_edition`, `reason_code`, `status_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A cache reports no hits after telemetry ingestion failed. Show unknown rather than verified zero and expose no key material in the diagnostic. For this module, compare closure over `capacity_reconciliation.rs`, `maintenance_receipt.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
