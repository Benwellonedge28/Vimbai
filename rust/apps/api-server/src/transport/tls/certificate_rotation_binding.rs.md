<!-- Api-Server certificate rotation binding; planned design only, no implementation claimed. -->

# Ownership

This file owns the certificate rotation binding contract for Api Server `transport/tls`. The planned target `src/transport/tls/certificate_rotation_binding.rs` appears in the pinned master at source line 620.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only; no action dispatch, authority change, live mutation or financial effect.

# Invariants

API preserves exact supplied values and distinguishes omission, null, zero and invalid. Cursor, cache or delivery status may not widen current access. For certificate rotation binding, validate the applicable transport / tls interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

# Integration

~~~text
typed request envelope and authorized owner query response
   ↓
Api-Server certificate rotation binding
   ↓
read projection and controlled client continuation
~~~

# Scalability

No semantic limit is imposed on eligible certificate rotation binding work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidEnvelope`, `CursorScopeMismatch`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `scope_ref`, `projection_revision`, `presence_kind`, `cursor_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Round-trip a scoped precise amount without rounding. After scope is changed, the old continuation is refused rather than exposing a different Book. Separately verify this certificate rotation binding read model reports unavailable rather than making an unqualified owner result appear complete.
