# Ownership

This file owns membership reconciliation for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:1195](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1195).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 1195 specifies src/offline_tenancy/reconciliation/membership_reconciliation.rs.

Required behavior: Preserve local uncommitted history but reject revoked membership on authoritative reconnect.

**File-specific invariant:** Reconciliation compares original stable membership and latest canonical lifecycle evidence; restored snapshot cannot reactivate revoked members or grant writer authority.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
membership reconciliation for Tenancy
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



### Revision 73: Membership Reconciliation For Tenancy

**Planned; NotRun.** `src/offline_tenancy/reconciliation/membership_reconciliation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 1195.

Preserve local uncommitted history but reject revoked membership on authoritative reconnect.

Acceptance: BK73-09 (NotRun): Open an archived Book with eligible read access but a revoked former member or writer is named in the package. Expected: History may stage read-only; current authoritative membership and writer fence are never inherited.

**File-specific proposed acceptance (NotRun):** An inert offline snapshot carries old active M1, current owner reports revoked M2. Preserve historical read-only record and current revocation, no activation.

Original acceptance trace: `BK73-09`. This is design qualification only; execution and owner acceptance remain NotRun.
