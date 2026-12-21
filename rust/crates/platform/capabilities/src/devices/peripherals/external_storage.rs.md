# Ownership

This file owns the external storage contract for Capabilities `devices/peripherals`. The planned target `src/devices/peripherals/external_storage.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at source line 1634.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

A route, a health transport response or last-known cache is not proof of availability. Unknown must stay unknown; resource pressure does not revoke rights or mutate financial state. For external storage, pin the devices / peripherals record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

External storage descriptor differentiates observed attachment from an independently measured available capacity.

# Integration

```text
scoped health, resource and offline evidence
   ↓
external storage
   ↓
availability projection and local runtime
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible external storage work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AvailabilityUnknown`, `StaleEvidence`, `BudgetExceeded`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `machine_id`, `provider_id`, `observed_at`, `health_revision`, `availability_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): An attached fixture volume has no capacity observation; projection shows attachment known and capacity unknown, not zero or unlimited.

Apply [C04](../../../CAPABILITIES-ACCEPTANCE-168.md#c04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
