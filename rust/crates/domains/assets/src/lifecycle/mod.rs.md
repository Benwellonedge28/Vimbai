<!-- Src Lifecycle interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `abandonment.rs`, `acquisition.rs`, `activation.rs`, `commissioning.rs`, `derecognition.rs`, `lifecycle_history.rs`, `replacement.rs`, `retirement.rs`, `state_machine.rs`, `suspension.rs`, `transitions.rs`. The pinned owner design declares `src/lifecycle/mod.rs` at line 256.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Physical transfer, maintenance status, sale, verified proceeds and derecognition are independently evidenced. Inventory ownership remains separate. Expose the mapped local interfaces: `abandonment.rs`, `acquisition.rs`, `activation.rs`, `commissioning.rs`, `derecognition.rs`, `lifecycle_history.rs`, `replacement.rs`, `retirement.rs`, `state_machine.rs`, `suspension.rs`, `transitions.rs`. Importing the module commits nothing and changes no authority. Verify the declared composition of these previously qualified child contracts: `abandonment.rs`, `acquisition.rs`, `activation.rs`, `commissioning.rs`, `derecognition.rs`, `lifecycle_history.rs`, `replacement.rs`, `retirement.rs`, `state_machine.rs`, `suspension.rs`, `transitions.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
authorized physical action and owner handoff evidence
   ↓
Src Lifecycle interface composition
   ↓
asset status and disposition reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible lifecycle module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PhysicalEventUnverified`, `ExitUnqualified`, `ProceedsUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_id`, `estate_ref`, `physical_event_ref`, `settlement_ref`, `disposal_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. An asset is retired and a USD300 quote exists, but no receipt or Accounting decision; mark retired while settlement and derecognition remain unconfirmed. For this module, compare closure over `abandonment.rs`, `acquisition.rs`, `activation.rs`, `commissioning.rs`, `derecognition.rs`, `lifecycle_history.rs`, `replacement.rs`, `retirement.rs`, `state_machine.rs`, `suspension.rs`, `transitions.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
