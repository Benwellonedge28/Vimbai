<!-- Maintenance authority receipt exchange contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the authority receipt exchange contract for Maintenance `synchronisation`. The planned target `src/synchronisation/authority_receipt_exchange.rs` appears in the pinned master at source line 3003.

# Does not own

This file does not own equipment actuation, asset title, stock authority, financial recognition, posting or supplier settlement; no live dispatch, equipment or vehicle control, hazardous procedures or financial effect.

# Invariants

Transport success or offline copy does not release assets or issue alerts to unauthorized recipients. Compliance completion requires its own evidence; preserve local pending changes. For authority receipt exchange, retain exact amount and unit, original transaction ID and owner evidence. Match only independently supported quantities/amounts and do not infer commitment from transport.

# Integration

~~~text
verified work stage and explicit access
   ↓
Maintenance authority receipt exchange contract
   ↓
authorized maintenance handoffs and notifications
~~~

# Scalability

No semantic limit is imposed on eligible authority receipt exchange work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DisclosureDenied`, `PostingUnknown`, `ApprovalMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `source_revision`, `asset_scope`, `event_id`, `approval_ref`, `owner_receipt_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Offline technician records a draft inspection marked pending. Reconnection without current approval preserves draft and produces no owner release or Ledger Services effect. Verify the authority receipt exchange result tracks its own scoped evidence; an unavailable owner result stays unresolved.
