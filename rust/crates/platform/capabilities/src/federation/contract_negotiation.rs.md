<!-- Federation / contract negotiation; planned design only, no implementation claimed. -->

# Ownership

This file owns the contract negotiation contract for Capabilities `federation`. The planned target `src/federation/contract_negotiation.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1786.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment. No protected effect is executed here.

# Invariants

Accept only registered internal typed capabilities, never arbitrary executable content. Capability request or message receipt is not independent domain completion. For contract negotiation, pin provider, applicable version and dependency evidence. Report unsupported, unknown and degraded separately; acknowledgement or registration is not readiness. Keep description, readiness, entitlement, authority and owner outcome independent.

# Integration

~~~text
approved registered business capability and typed request
   ↓
Federation / contract negotiation
   ↓
authorized independent domain owner
~~~

# Scalability

No semantic limit is imposed on eligible contract negotiation work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityUnqualified`, `InputInvalid`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `operation_id`, `input_contract`, `scope_id`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** At src/federation/contract_negotiation.rs, use an isolated fixture for this contract: For contract negotiation, pin provider, applicable version and dependency evidence. Feed a contrasting observation with identical presentation but conflicting provenance; verify the original scope and no protected effect.
