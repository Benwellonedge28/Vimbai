# Ownership

This file owns lifecycle validation for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:612](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L612).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 612 specifies src/membership/validation/lifecycle_validation.rs.

Required behavior: Block revocation-to-active on ordinary edits, restoration or migration without independent decision.

**File-specific invariant:** Validate requested lifecycle predecessor and proposed successor against current recorded revision; restored historic active label cannot overwrite revoked or suspended state.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
lifecycle validation for Tenancy
   ↓
authorised Book service, Access Control or Security policy consumer
```

# Scalability

No semantic limit is imposed on qualified Books, memberships or retained history. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, generation cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, Book/organisation identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited.


---



### Revision 73: Lifecycle Validation For Tenancy

**Planned; NotRun.** `src/membership/validation/lifecycle_validation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 612.

Block revocation-to-active on ordinary edits, restoration or migration without independent decision.

Acceptance: BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited.

**File-specific proposed acceptance (NotRun):** An archived active descriptor E1 followed by current revoked E2; proposed transition uses stale E1. Reject stale lifecycle candidate and retain E2.

Original acceptance trace: `BK73-09`. This is design qualification only; execution and owner acceptance remain NotRun.
