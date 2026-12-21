<!-- Purchases offline approval evidence contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the offline approval evidence contract for Purchases `offline`. The planned target `src/offline/offline_approval_evidence.rs` appears in the pinned master at source line 2460.

# Does not own

This file does not own Inventory acceptance, bank movement, Accounts Payable recognition, ledger posting or authoritative supplier identity; no live external communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

A transport ACK is not stock acceptance, posting, payment or compliance. Recheck current authority after reconnect; do not widen supplier or Book scope through an offline message. For offline approval evidence, preserve scoped original identity and verified checkpoints. Resolve uncertain writes via independent durable owner outcomes; recovered data does not confer current write authority

# Integration

~~~text
authorized purchase-event evidence and current audience
   ↓
Purchases offline approval evidence contract
   ↓
owned inventory, payables and reporting interfaces
~~~

# Scalability

No semantic limit is imposed on eligible offline approval evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect

# Errors

Return `AuthorityStale`, `OwnerUnconfirmed`, `DisclosureDenied`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved

# Serialization

Version `event_id`, `scope_ref`, `decision_revision`, `accepted_quantity`, `owner_outcome_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): Offline receipt upload succeeds before inspection. Reader sees received-provisional, not stock or liability accepted. Check the archived offline approval evidence invariant at this exact owner boundary. Assert that missing or incompatible proof does not qualify a new dependent effect
