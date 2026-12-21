# Ownership

This file owns the missing requirements contract for Capabilities `resolution/explanation`. The planned target `src/resolution/explanation/missing_requirements.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at pinned source line 1077.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Accept only registered internal typed capabilities, never arbitrary executable content. Capability request or message receipt is not independent domain completion. For missing requirements, pin the resolution / explanation record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

Explain missing relevant requirements separately from satisfied inputs and unavailable verification.

# Integration

```text
approved registered business capability and typed request
   ↓
missing requirements
   ↓
authorized independent domain owner
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible missing requirements work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `CapabilityUnqualified`, `InputInvalid`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `operation_id`, `input_contract`, `scope_id`, `effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): One required package verified, second has absent edition evidence. Display both dispositions; do not turn absence into a refusal for unrelated feature.

Original acceptance context: Apply [C06](../../../CAPABILITIES-ACCEPTANCE-168.md#c06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
