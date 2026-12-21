<!-- External Evidence Validation; planned design only, no implementation claimed. -->

# Ownership

This file owns the external evidence validation contract for Maintenance `security`. The pinned owner design declares `src/security/external_evidence_validation.rs` at line 3173.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement.

# Invariants

Transport success or offline copy does not release assets or issue alerts to unauthorized recipients. Compliance completion requires its own evidence; preserve local pending changes. For external evidence validation, distinguish not-run, incomplete, verified empty and observed result. Pin original inputs and disclose only authorized evidence.

# Integration

~~~text
verified work stage and explicit access
   ↓
External Evidence Validation
   ↓
authorized maintenance handoffs and notifications
~~~

# Scalability

No semantic limit is imposed on eligible external evidence validation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `PostingUnknown`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `asset_scope`, `event_id`, `approval_ref`, `owner_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Offline technician records a draft inspection marked pending. Reconnection without current approval preserves draft and produces no owner release or Ledger Services effect. For the external evidence validation boundary, assert the named invariant without changing owner state; record missing coverage separately.
