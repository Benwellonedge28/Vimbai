<!-- Supplier Qualification Reference evidence boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the supplier qualification reference contract for Purchases `compliance`. The pinned owner design declares `src/compliance/supplier_qualification_reference.rs` at line 2705.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

A transport ACK is not stock acceptance, posting, payment or compliance. Recheck current authority after reconnect; do not widen supplier or Book scope through an offline message. For supplier qualification reference, retain exact amount and unit, original transaction ID and owner evidence. Match only independently supported quantities/amounts and do not infer commitment from transport.

# Integration

~~~text
authorized purchase-event evidence and current audience
   ↓
Supplier Qualification Reference evidence boundary
   ↓
owned inventory, payables and reporting interfaces
~~~

# Scalability

No semantic limit is imposed on eligible supplier qualification reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityStale`, `OwnerUnconfirmed`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `scope_ref`, `decision_revision`, `accepted_quantity`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** **NotRun.** Offline receipt upload succeeds before inspection. Reader sees received-provisional, not stock or liability accepted. At the supplier qualification reference boundary, make the original observation incomplete while retaining the prior qualified record. Verify the declared invariant explicitly: For supplier qualification reference, retain exact amount and unit, original transaction ID and owner evidence. Compare the independent source result, not an inferred write.
