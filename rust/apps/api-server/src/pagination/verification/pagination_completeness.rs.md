<!-- Api-Server pagination completeness; planned design only, no implementation claimed. -->

# Ownership

This file owns the pagination completeness contract for Api Server `pagination/verification`. The planned target `src/pagination/verification/pagination_completeness.rs` appears in the pinned master at source line 3513.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only; no action dispatch, authority change, live mutation or financial effect.

# Invariants

API preserves exact supplied values and distinguishes omission, null, zero and invalid. Cursor, cache or delivery status may not widen current access. For pagination completeness, validate the applicable pagination / verification interface against its edition and scope. Separate requests, qualified outcomes and unknown response states.

# Integration

~~~text
typed request envelope and authorized owner query response
   ↓
Api-Server pagination completeness
   ↓
read projection and controlled client continuation
~~~

# Scalability

No semantic limit is imposed on eligible pagination completeness work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidEnvelope`, `CursorScopeMismatch`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `scope_ref`, `projection_revision`, `presence_kind`, `cursor_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Round-trip a scoped precise amount without rounding. After scope is changed, the old continuation is refused rather than exposing a different Book. Separately verify this pagination completeness read model reports unavailable rather than making an unqualified owner result appear complete.
