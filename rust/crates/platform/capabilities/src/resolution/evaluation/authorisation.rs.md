<!-- Resolution / authorisation; planned design only, no implementation claimed. -->

# Ownership

This file owns the authorisation contract for Capabilities `resolution/evaluation`. The planned target `src/resolution/evaluation/authorisation.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at source line 1071.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected action is initiated here.

# Invariants

Accept only registered internal typed capabilities, never arbitrary executable content. Capability request or message receipt is not independent domain completion. For authorisation, use current scoped authority and explicit policy edition; cached or commercial status cannot broaden rights. Redact private details in failure and diagnostics. Availability, entitlement, authorization and independently evidenced owner outcomes are distinct states.

# Integration

~~~text
approved registered business capability and typed request
   ↓
Resolution / authorisation
   ↓
authorized independent domain owner
~~~

# Scalability

No semantic limit is imposed on eligible authorisation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityUnqualified`, `InputInvalid`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `operation_id`, `input_contract`, `scope_id`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** Use positive and violating scoped fixtures for this rule: For authorisation, use current scoped authority and explicit policy edition; cached or commercial status cannot broaden rights. Repeat the valid fixture with the same display label but a revoked or unrelated scope; neither existence nor private metadata may leak.
