<!-- Api-Server outbound transport binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the outbound transport binding contract for Api Server `outbound`. The planned target `src/outbound/outbound_transport_binding.rs` appears in the pinned master at source line 3877.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Only registered scoped exchange, with no arbitrary external destinations or commands. Transfer completion and outbox acknowledgement are not owner application. Recheck access at resume and delivery. Allow only typed application requests to registered scoped services. A caller cannot supply an arbitrary destination, and transport cannot promote effect status.

# Integration

~~~text
authorized peer, document and delivery projection
   ↓
Api-Server outbound transport binding
   ↓
staged exchange and independently qualified application
~~~

# Scalability

No semantic limit is imposed on eligible outbound transport binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `TransferIncomplete`, `DestinationUnapproved`, `RevokedAudience`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scope_ref`, `upload_id`, `original_operation_id`, `checkpoint`, `projection_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Two of three artifact chunks arrive, then recipient access is revoked. Retain staged progress but no new protected disclosure or completed business state. Separately verify this outbound transport binding read model reports unavailable rather than making an unqualified owner result appear complete.
