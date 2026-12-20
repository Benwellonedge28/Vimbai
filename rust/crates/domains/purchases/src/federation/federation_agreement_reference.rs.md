<!-- Purchases federation agreement reference contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the federation agreement reference contract for Purchases `federation`. The planned target `src/federation/federation_agreement_reference.rs` appears in the pinned master at source line 2566.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

A transport ACK is not stock acceptance, posting, payment or compliance. Recheck current authority after reconnect; do not widen supplier or Book scope through an offline message. For federation agreement reference, respect current verified Book scope and approved owner interface; avoid stale or broader disclosure. Data presence or a local process does not grant access

# Integration

~~~text
authorized purchase-event evidence and current audience
   ↓
Purchases federation agreement reference contract
   ↓
owned inventory, payables and reporting interfaces
~~~

# Scalability

No semantic limit is imposed on eligible federation agreement reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `AuthorityStale`, `OwnerUnconfirmed`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `event_id`, `scope_ref`, `decision_revision`, `accepted_quantity`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Offline receipt upload succeeds before inspection. Reader sees received-provisional, not stock or liability accepted. Exercise the archived federation agreement reference invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
