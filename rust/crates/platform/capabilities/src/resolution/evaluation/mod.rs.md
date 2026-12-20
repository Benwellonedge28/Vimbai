<!-- Src Resolution Evaluation composition boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns the src resolution evaluation module surface and declared child composition, including `applicability.rs`, `authorisation.rs`, `compatibility.rs`, `configuration.rs`, `dependencies.rs`, `entitlement.rs`, `evidence_freshness.rs`, `operational_state.rs`, `provider.rs`, `registration.rs`, `resources.rs`. The pinned owner design declares `src/resolution/evaluation/mod.rs` at line 1062.

# Does not own

This file does not own reinterpreting child records, system-wide authority, or external effects on import.

# Invariants

Accept only registered internal typed capabilities, never arbitrary executable content. Capability request or message receipt is not independent domain completion. Expose the mapped local interfaces: `applicability.rs`, `authorisation.rs`, `compatibility.rs`, `configuration.rs`, `dependencies.rs`, `entitlement.rs`, `evidence_freshness.rs`, `operational_state.rs`, `provider.rs`, `registration.rs`, `resources.rs`. Importing has no payment, authority, activation or execution side effects. Keep the previously verified interfaces `applicability.rs`, `authorisation.rs`, `compatibility.rs`, `configuration.rs`, `dependencies.rs`, `entitlement.rs`, `evidence_freshness.rs`, `operational_state.rs`, `provider.rs`, `registration.rs`, `resources.rs` in their declared ownership scopes. Composition does not itself apply a business effect.

# Integration

~~~text
approved registered business capability and typed request
   ↓
Src Resolution Evaluation composition boundary
   ↓
authorized independent domain owner
~~~

# Scalability

No semantic limit is imposed on eligible resolution / evaluation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityUnqualified`, `InputInvalid`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `operation_id`, `input_contract`, `scope_id`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. A registered internal task accepts a request then loses its reply; resolve original operation using owner evidence, not success by transport or repeat effect. Exercise the composition with the verified neighboring interfaces `applicability.rs`, `authorisation.rs`, `compatibility.rs`, `configuration.rs`, `dependencies.rs`, `entitlement.rs`, `evidence_freshness.rs`, `operational_state.rs`, `provider.rs`, `registration.rs`, `resources.rs`. Omit one required child from the synthetic manifest to verify explicit incomplete composition; the remaining children must preserve their own contracts and no external effect occurs.
