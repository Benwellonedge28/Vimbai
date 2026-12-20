<!-- Documentation requirements; planned design only, no implementation claimed. -->

# Ownership

This file owns the documentation requirements contract for Purchases `compliance`. The pinned owner design declares `src/compliance/documentation_requirements.rs` at line 2710.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity.

# Invariants

A transport ACK is not stock acceptance, posting, payment or compliance. Recheck current authority after reconnect; do not widen supplier or Book scope through an offline message. For documentation requirements, carry compliance data with immutable identity, effective scope and version. Evidence from each owner advances only its own outcome.

# Integration

~~~text
authorized purchase-event evidence and current audience
   ↓
Documentation requirements
   ↓
owned inventory, payables and reporting interfaces
~~~

# Scalability

No semantic limit is imposed on eligible documentation requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AuthorityStale`, `OwnerUnconfirmed`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `event_id`, `scope_ref`, `decision_revision`, `accepted_quantity`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Offline receipt upload succeeds before inspection. Reader sees received-provisional, not stock or liability accepted. For documentation requirements, run the following synthetic assertion without contacting real owners or providers: Give two revisions identical totals but different qualified source rows. Replay the original cut without mixing rows from the newer cut.
