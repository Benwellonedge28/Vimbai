<!-- Assets physical verification contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the physical verification contract for Assets `physical_management`. The planned target `src/physical_management/physical_verification.rs` appears in the pinned master at source line 636.

# Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting; no external dispatch, physical control, or financial effect.

# Invariants

Physical transfer, maintenance status, sale, verified proceeds and derecognition are independently evidenced. Inventory ownership remains separate. For physical verification, bind the physical management record to its stable scope, source edition and effective interval. A linked record cannot establish a downstream fact without independent evidence.

# Integration

~~~text
authorized physical action and owner handoff evidence
   ↓
Assets physical verification contract
   ↓
asset status and disposition reconciliation
~~~

# Scalability

No semantic limit is imposed on eligible physical verification work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `PhysicalEventUnverified`, `ExitUnqualified`, `ProceedsUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_id`, `estate_ref`, `physical_event_ref`, `settlement_ref`, `disposal_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** An asset is retired and a USD300 quote exists, but no receipt or Accounting decision; mark retired while settlement and derecognition remain unconfirmed. Separate synthetic fixture: Keep the numeric values equal but substitute the scoped physical verification evidence from another Book or owner revision. The result remains unqualified; neither source record is rewritten.
