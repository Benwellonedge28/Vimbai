<!-- Maintenance Agreement Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the maintenance agreement reference contract for Maintenance `federation`. The pinned owner design declares `src/federation/maintenance_agreement_reference.rs` at line 3084.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Transport success or offline copy does not release assets or issue alerts to unauthorized recipients. Compliance completion requires its own evidence; preserve local pending changes. For maintenance agreement reference, preserve exact asset or work-order scope and evidence edition. Administrative records do not control equipment; an unresolved inspection or quality finding remains open.

# Integration

~~~text
verified work stage and explicit access
   ↓
Maintenance Agreement Reference evidence boundary
   ↓
authorized maintenance handoffs and notifications
~~~

# Scalability

No semantic limit is imposed on eligible maintenance agreement reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `PostingUnknown`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `asset_scope`, `event_id`, `approval_ref`, `owner_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Offline technician records a draft inspection marked pending. Reconnection without current approval preserves draft and produces no owner release or Ledger Services effect. At the maintenance agreement reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify: For maintenance agreement reference, preserve exact asset or work-order scope and evidence edition. Compare source result, not an inferred write.
