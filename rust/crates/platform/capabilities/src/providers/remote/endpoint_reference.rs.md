# Ownership

This file owns the endpoint reference contract for Capabilities `providers/remote`. The planned target `src/providers/remote/endpoint_reference.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at source line 839.

Exact owning design pin: [rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md:839](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md#L839).

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Catalogue presence describes a function, not a running implementation, entitlement or permission. Keep names stable across ownership-contract revisions. For endpoint reference, pin the providers / remote record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

**File-specific invariant:** Remote provider endpoint descriptor stores opaque catalog reference and required edition, not a live address access operation or eligibility decision. Missing independent provider result leaves availability unknown.

# Integration

```text
registered owner contracts and stable identifiers
   ↓
endpoint reference
   ↓
capability descriptor and discovery readers
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible endpoint reference work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DescriptorInvalid`, `OwnerUnknown`, `ProviderAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `owner_ref`, `descriptor_revision`, `provider_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C01](../../../CAPABILITIES-ACCEPTANCE-168.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two fixture provider endpoint references same display label, only one has qualified availability report. Other remains Unknown, no connection opened.

Original acceptance trace: `rust/crates/platform/capabilities/CAPABILITIES-ACCEPTANCE-168.md#c01`. This is design qualification only; execution and owner acceptance remain NotRun.
