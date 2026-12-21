# Ownership

This file owns the registration contract for Capabilities `providers`. The planned target `src/providers/registration.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at pinned source line 825.

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Catalogue presence describes a function, not a running implementation, entitlement or permission. Keep names stable across ownership-contract revisions. For registration, pin the providers record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

Catalogue registration does not qualify executable provider until independently approved selection.

# Integration

```text
registered owner contracts and stable identifiers
   ↓
registration
   ↓
capability descriptor and discovery readers
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible registration work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DescriptorInvalid`, `OwnerUnknown`, `ProviderAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `owner_ref`, `descriptor_revision`, `provider_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Register descriptor and one inert but pending provider candidate; available result remains false, then qualified registration updates only its own descriptor state.

Original acceptance context: Apply [C01](../../CAPABILITIES-ACCEPTANCE-168.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
