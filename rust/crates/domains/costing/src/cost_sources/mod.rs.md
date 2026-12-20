<!-- Src Cost Sources interface composition; planned design only, no implementation claimed. -->

# Ownership

This file owns the own-module composition and compatible declared child surfaces `accrued_cost_reference.rs`, `asset_source_reference.rs`, `contract_source_reference.rs`, `cost_capture_receipt.rs`, `cost_capture_request.rs`, `cost_capture_result.rs`, `cost_capture_validation.rs`, `cost_source.rs`, `direct_cost_capture.rs`, `duplicate_cost_detection.rs`, `estimated_cost_capture.rs`, `estimated_source_reference.rs`, `indirect_cost_capture.rs`, `inventory_source_reference.rs`, `ledger_source_reference.rs`, `manual_source_reference.rs`, `payroll_source_reference.rs`, `procurement_source_reference.rs`, `resource_consumption_capture.rs`, `source_event_capture.rs`, `utility_source_reference.rs`. The pinned owner design declares `src/cost_sources/mod.rs` at line 756.

# Does not own

This file does not own transferring child responsibility, replacing owner results or causing a write on import.

# Invariants

Capture exactly once per qualified source component and costing purpose; a correction references its predecessor. Source existence, capture acknowledgement and durable owner commitment are distinct. Declare only these mapped child interfaces: `accrued_cost_reference.rs`, `asset_source_reference.rs`, `contract_source_reference.rs`, `cost_capture_receipt.rs`, `cost_capture_request.rs`, `cost_capture_result.rs`, `cost_capture_validation.rs`, `cost_source.rs`, `direct_cost_capture.rs`, `duplicate_cost_detection.rs`, `estimated_cost_capture.rs`, `estimated_source_reference.rs`, `indirect_cost_capture.rs`, `inventory_source_reference.rs`, `ledger_source_reference.rs`, `manual_source_reference.rs`, `payroll_source_reference.rs`, `procurement_source_reference.rs`, `resource_consumption_capture.rs`, `source_event_capture.rs`, `utility_source_reference.rs`. Registration does not execute work. Verify the declared composition of these previously qualified child contracts: `accrued_cost_reference.rs`, `asset_source_reference.rs`, `contract_source_reference.rs`, `cost_capture_receipt.rs`, `cost_capture_request.rs`, `cost_capture_result.rs`, `cost_capture_validation.rs`, `cost_source.rs`, `direct_cost_capture.rs`, `duplicate_cost_detection.rs`, `estimated_cost_capture.rs`, `estimated_source_reference.rs`, `indirect_cost_capture.rs`, `inventory_source_reference.rs`, `ledger_source_reference.rs`, `manual_source_reference.rs`, `payroll_source_reference.rs`, `procurement_source_reference.rs`, `resource_consumption_capture.rs`, `source_event_capture.rs`, `utility_source_reference.rs`. The containing module does not absorb or silently grant a sibling role.

# Integration

~~~text
approved source-evidence owners
   ↓
Src Cost Sources interface composition
   ↓
cost accumulation and reporting
~~~

# Scalability

No semantic limit is imposed on legitimate cost sources module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`SourceMissing`, `SourceConflict`, `DuplicateSource`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SourceRef`, `SourceRevision`, `ComponentId`, `BookId`, `Currency`, `ExactAmount`, `OperationId`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

**Proposed; NotRun.** NotRun. Capture USD 20 from one accepted source component twice, then correct it to USD 22. The net eligible cost is USD 22, with both revisions visible; the retry never adds USD 20 again. For this module, compare closure over `accrued_cost_reference.rs`, `asset_source_reference.rs`, `contract_source_reference.rs`, `cost_capture_receipt.rs`, `cost_capture_request.rs`, `cost_capture_result.rs`, `cost_capture_validation.rs`, `cost_source.rs`, `direct_cost_capture.rs`, `duplicate_cost_detection.rs`, `estimated_cost_capture.rs`, `estimated_source_reference.rs`, `indirect_cost_capture.rs`, `inventory_source_reference.rs`, `ledger_source_reference.rs`, `manual_source_reference.rs`, `payroll_source_reference.rs`, `procurement_source_reference.rs`, `resource_consumption_capture.rs`, `source_event_capture.rs`, `utility_source_reference.rs` at one compatible edition versus an unavailable required child. The second case remains explicitly incomplete; a present sibling cannot fill the missing owner result and no external effect is observed.
