<!-- Resolution / evidence freshness; planned design only, no implementation claimed. -->

# Ownership

This file owns the evidence freshness contract for Capabilities `resolution/evaluation`. The planned target `src/resolution/evaluation/evidence_freshness.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at source line 1073.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated here.

# Invariants

Accept only registered internal typed capabilities, never arbitrary executable content. Capability request or message receipt is not independent domain completion. For evidence freshness, pin the resolution / evaluation record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes. Availability, entitlement, authorization and independently evidenced owner outcomes are distinct states.

# Integration

~~~text
approved registered business capability and typed request
   ↓
Resolution / evidence freshness
   ↓
authorized independent domain owner
~~~

# Scalability

No semantic limit is imposed on eligible evidence freshness work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityUnqualified`, `InputInvalid`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `operation_id`, `input_contract`, `scope_id`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For evidence freshness, pin the resolution / evaluation record, effective window and scope. Advance the injected clock across the relevant half-open interval boundary, then present the previously valid version; verify the returned stale, unknown, or ineligible state without extending it.
