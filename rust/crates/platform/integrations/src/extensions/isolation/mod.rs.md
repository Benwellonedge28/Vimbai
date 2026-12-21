# Ownership

This file owns the extensions / isolation module surface contract for Integrations `extensions/isolation`. The planned target `src/extensions/isolation/mod.rs` appears in the [pinned master](../../../INTEGRATIONS-DESIGN.md) at source line 2102.

Exact owning design pin: [rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md:2102](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/integrations/INTEGRATIONS-DESIGN.md#L2102).

# Does not own

This file does not own ledger posting, Accounting meaning, transport-layer authority, custody, arbitrary remote execution or workflow engines.

# Invariants

Simulated and observed results are different; no live external calls, arbitrary execution or third-party contacts in tests. Existing legacy GraphQL fixture results remain marked only as compatibility evidence. Expose the mapped local interfaces: `network_requirements.rs`, `resource_requirements.rs`, `runtime_binding.rs`, `sandbox_requirements.rs`. Importing does not call a provider, dispatch delivery or apply effects.

**File-specific invariant:** Inert owner-local facade exposes declared extension policy/containment requirement descriptors and supplied review status. Import cannot execute or issue authority. Exact direct Rust child contracts: sandbox_requirements.rs, runtime_binding.rs, network_requirements.rs, resource_requirements.rs. Direct owner-local child contracts: `network_requirements.rs.md`, `resource_requirements.rs.md`, `runtime_binding.rs.md`, `sandbox_requirements.rs.md`.

# Integration

```text
approved synthetic observations and closed fixture interfaces
   ↓
extensions / isolation module surface
   ↓
integration verification and operators
```

Preserve original scoped source and exact evidence; staged, admitted, transport acknowledged, receiver processed, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible extensions / isolation module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SimulatedOnly`, `UnavailableEvidence`, `NotRun`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `evidence_kind`, `fixture_id`, `request_edition`, `expected_owner_status`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [I06](../../../INTEGRATIONS-ACCEPTANCE-169.md#i06) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy extension versions share title but scope review pointer coverage differs. Reader no extension execution.

Original acceptance trace: `rust/crates/platform/integrations/INTEGRATIONS-ACCEPTANCE-169.md#i06`. This is design qualification only; execution and owner acceptance remain NotRun.
