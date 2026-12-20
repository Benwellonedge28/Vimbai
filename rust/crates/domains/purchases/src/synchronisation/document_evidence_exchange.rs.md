<!-- Purchases document evidence exchange contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the document evidence exchange contract for Purchases `synchronisation`. The planned target `src/synchronisation/document_evidence_exchange.rs` appears in the pinned master at source line 2492.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

A transport ACK is not stock acceptance, posting, payment or compliance. Recheck current authority after reconnect; do not widen supplier or Book scope through an offline message. For document evidence exchange, distinguish not-run, incomplete, verified empty and observed result. Pin original inputs and disclose only authorized evidence

# Integration

~~~text
authorized purchase-event evidence and current audience
   ↓
Purchases document evidence exchange contract
   ↓
owned inventory, payables and reporting interfaces
~~~

# Scalability

No semantic limit is imposed on eligible document evidence exchange work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `AuthorityStale`, `OwnerUnconfirmed`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `event_id`, `scope_ref`, `decision_revision`, `accepted_quantity`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Offline receipt upload succeeds before inspection. Reader sees received-provisional, not stock or liability accepted. Exercise the archived document evidence exchange invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
