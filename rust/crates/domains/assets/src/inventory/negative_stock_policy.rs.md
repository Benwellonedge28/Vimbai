<!-- Assets negative stock policy contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the negative stock policy contract for Assets `inventory`. The planned target `src/inventory/negative_stock_policy.rs` appears in the pinned master at source line 508.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting; no external dispatch, physical control, or financial effect.

# Invariants

Physical transfer, maintenance status, sale, verified proceeds and derecognition are independently evidenced. Inventory ownership remains separate. For negative stock policy, bind the inventory record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

# Integration

~~~text
authorized physical action and owner handoff evidence
   ↓
Assets negative stock policy contract
   ↓
asset status and disposition reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible negative stock policy work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PhysicalEventUnverified`, `ExitUnqualified`, `ProceedsUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_id`, `estate_ref`, `physical_event_ref`, `settlement_ref`, `disposal_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An asset is retired and a USD300 quote exists, but no receipt or Accounting decision; mark retired while settlement and derecognition remain unconfirmed. Separate negative fixture: keep the other pinned inputs and the numeric value equal, but substitute the evidence record for negative stock policy from another Book or owner revision. The current negative stock policy evidence must not qualify, even with equal values; neither record is rewritten.
