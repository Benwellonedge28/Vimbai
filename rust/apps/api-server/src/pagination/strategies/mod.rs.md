<!-- Src Pagination Strategies composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src pagination strategies module surface and declared child composition, including `keyset_binding.rs`, `legacy_offset_binding.rs`, `snapshot_binding.rs`. The pinned owner design declares `src/pagination/strategies/mod.rs` at line 3506.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

API preserves exact supplied values and distinguishes omission, null, zero and invalid. Cursor, cache or delivery status may not widen current access. Expose only mapped local interfaces: `keyset_binding.rs`, `legacy_offset_binding.rs`, `snapshot_binding.rs`. Imports perform no work and confer no authority. Keep the previously verified interfaces `keyset_binding.rs`, `legacy_offset_binding.rs`, `snapshot_binding.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
typed request envelope and authorized owner query response
   ↓
Src Pagination Strategies composition boundary
   ↓
read projection and controlled client continuation
~~~

# Scalability

No semantic limit is imposed on eligible pagination / strategies module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidEnvelope`, `CursorScopeMismatch`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `schema_edition`, `scope_ref`, `projection_revision`, `presence_kind`, `cursor_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Round-trip a scoped precise amount without rounding. After scope is changed, the old continuation is refused rather than exposing a different Book. Exercise the composition with the verified neighboring interfaces `keyset_binding.rs`, `legacy_offset_binding.rs`, `snapshot_binding.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
