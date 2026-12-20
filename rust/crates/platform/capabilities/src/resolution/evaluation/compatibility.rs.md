<!-- Capabilities compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility contract for Capabilities `resolution/evaluation`. The planned target `src/resolution/evaluation/compatibility.rs` appears in the pinned master at source line 1068.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment; no action dispatch, authority change, live mutation or financial effect.

# Invariants

Accept only registered internal typed capabilities, never arbitrary executable content. Capability request or message receipt is not independent domain completion. For compatibility, carry original identity, edition and accepted checkpoint. Treat uncertain owner results as pending until original evidence resolves; prior caches cannot grant new rights.

# Integration

~~~text
approved registered business capability and typed request
   ↓
Capabilities compatibility
   ↓
authorized independent domain owner
~~~

# Scalability

No semantic limit is imposed on eligible compatibility work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityUnqualified`, `InputInvalid`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `operation_id`, `input_contract`, `scope_id`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** A registered internal task accepts a request then loses its reply; resolve original operation using owner evidence, not success by transport or repeat effect. Separately verify this compatibility read model reports unavailable rather than making an unqualified owner result appear complete.
