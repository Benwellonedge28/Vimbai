# Ownership

This file owns the lib contract for Capabilities `src`. The planned target `src/lib.rs` appears in the [pinned master](../CAPABILITIES-DESIGN.md) at source line 394.

Exact owning design pin: [rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md:394](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md#L394).

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Catalogue presence describes a function, not a running implementation, entitlement or permission. Keep names stable across ownership-contract revisions. For lib, pin the src record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

**File-specific invariant:** Crate root exposes exact owner-local catalogue, lifecycle and interface families without performing capability activation or granting authority when imported. A missing independently matched current result remains unresolved even when a capability descriptor exists. Direct owner-local child contracts: `activation/mod.rs.md`, `administration/mod.rs.md`, `authorisation/mod.rs.md`, `availability/mod.rs.md`, `classification/mod.rs.md`, `compatibility/mod.rs.md`, `concurrency/mod.rs.md`, `configuration/mod.rs.md`, `context/mod.rs.md`, `dependencies/mod.rs.md`, `deployment/mod.rs.md`, `descriptors/mod.rs.md`, `devices/mod.rs.md`, `diagnostics/mod.rs.md`, `discovery/mod.rs.md`, `distributed/mod.rs.md`, `entitlements/mod.rs.md`, `events/mod.rs.md`, `evidence/mod.rs.md`, `execution/mod.rs.md`, `extensions/mod.rs.md`, `federation/mod.rs.md`, `foundation/mod.rs.md`, `identifiers/mod.rs.md`, `lifecycle/mod.rs.md`, `migration/mod.rs.md`, `negotiation/mod.rs.md`, `offline/mod.rs.md`, `packs/mod.rs.md`, `performance/mod.rs.md`, `persistence/mod.rs.md`, `presentation/mod.rs.md`, `privacy/mod.rs.md`, `profiles/mod.rs.md`, `providers/mod.rs.md`, `registry/mod.rs.md`, `resilience/mod.rs.md`, `resolution/mod.rs.md`, `resources/mod.rs.md`, `security/mod.rs.md`, `validation/mod.rs.md`, `verification/mod.rs.md`, `versioning/mod.rs.md`.

# Integration

```text
registered owner contracts and stable identifiers
   ↓
lib
   ↓
capability descriptor and discovery readers
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DescriptorInvalid`, `OwnerUnknown`, `ProviderAmbiguous`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `capability_id`, `owner_ref`, `descriptor_revision`, `provider_id`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C01](../CAPABILITIES-ACCEPTANCE-168.md#c01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy catalogue records feature C and provider reference P but independent readiness qualification is absent. Root exposes descriptive catalogue and unresolved result; no action or provider call.

Original acceptance trace: `rust/crates/platform/capabilities/CAPABILITIES-ACCEPTANCE-168.md#c01`. This is design qualification only; execution and owner acceptance remain NotRun.
