<!-- Events / compatibility changed; planned design only, no implementation claimed. -->

# Ownership

This file owns the compatibility changed contract for Capabilities `events`. The planned target `src/events/compatibility_changed.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1987.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected effect is executed here.

# Invariants

Accept only registered internal typed capabilities, never arbitrary executable content. Capability request or message receipt is not independent domain completion. For compatibility changed, carry original identity, edition and accepted checkpoint. Treat uncertain owner results as pending until original evidence resolves; prior caches cannot grant new rights. Keep description, readiness, entitlement, authority and owner outcome independent.

# Integration

~~~text
approved registered business capability and typed request
   ↓
Events / compatibility changed
   ↓
authorized independent domain owner
~~~

# Scalability

No semantic limit is imposed on eligible compatibility changed work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityUnqualified`, `InputInvalid`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `operation_id`, `input_contract`, `scope_id`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/events/compatibility_changed.rs, use an isolated fixture for this contract: For compatibility changed, carry original identity, edition and accepted checkpoint. Remove one independently qualifying reference; report unavailable, incomplete, or unknown rather than promoting readiness.
