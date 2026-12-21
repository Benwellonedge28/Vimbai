# Ownership

This file owns the signature evidence contract for Capabilities `packs/verification`. The planned target `src/packs/verification/signature_evidence.rs` appears in the [pinned master](../../../CAPABILITIES-DESIGN.md) at source line 1446.

Exact owning design pin: [rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md:1446](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md#L1446).

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Profile activation is a typed compatible selection, not a new Book grant. Preserve legacy profile history; unsupported/unknown IDs cannot infer Personal or Business silently. For signature evidence, pin the packs / verification record, effective window and scope. Distinguish configuration, requested changes and verified owner outcomes.

**File-specific invariant:** Retain opaque verification-result reference issued by established owner interface and its candidate pack edition; missing or invalid result cannot qualify pack. No signature generation, secret material or verification algorithm is owned.

# Integration

```text
verified Book profile and versioned capability set
   ↓
signature evidence
   ↓
Flutter presentation and qualified resolution
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible signature evidence work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ProfileAmbiguous`, `ConfigurationConflict`, `MigrationUnverified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `book_type_id`, `profile_revision`, `capability_id`, `legacy_mapping_ref`, `configuration_revision`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C02](../../../CAPABILITIES-ACCEPTANCE-168.md#c02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Stub verifier returns Unknown for synthetic pack edition P2, while a prior valid report refers to P1. P2 remains unqualified, no activation or package execution.

Original acceptance trace: `rust/crates/platform/capabilities/CAPABILITIES-ACCEPTANCE-168.md#c02`. This is design qualification only; execution and owner acceptance remain NotRun.
