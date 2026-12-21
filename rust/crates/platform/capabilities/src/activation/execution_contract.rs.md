# Ownership

This file owns the execution contract contract for Capabilities `activation`. The planned target `src/activation/execution_contract.rs` appears in the [pinned master](../../CAPABILITIES-DESIGN.md) at source line 1333.

Exact owning design pin: [rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md:1333](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/capabilities/CAPABILITIES-DESIGN.md#L1333).

# Does not own

This file does not own Book profiles, identity, access grants, billing, domain execution, financial effects or runtime deployment.

# Invariants

Reject unresolved or cyclic dependencies before marking available; activation grants no authorization. Unknown required versions cannot silently choose incompatible implementations. For execution contract, accept only typed approved business capability inputs. No arbitrary payload execution, external destinations or effects. Confirm completion independently with the owning service.

**File-specific invariant:** Capability activation interface requires exact supported provider edition and independent owner qualification; missing result leaves activation unavailable and does not run capability.

# Integration

```text
approved provider inventory and available version evidence
   ↓
execution contract
   ↓
admission and deployment review
```

Preserve original scoped source and exact evidence; published plan or descriptor, eligible, authorized, available, and independently applied are distinct.

# Scalability

No semantic limit is imposed on eligible execution contract work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `DependencyCycle`, `VersionUnsupported`, `ActivationUnconfirmed`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `version_range`, `provider_revision`, `dependency_graph`, `activation_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [C03](../../CAPABILITIES-ACCEPTANCE-168.md#c03) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Fixture activation request references C2 while supplied owner result C1. Return mismatch/blocked, active state unchanged.

Original acceptance trace: `rust/crates/platform/capabilities/CAPABILITIES-ACCEPTANCE-168.md#c03`. This is design qualification only; execution and owner acceptance remain NotRun.
