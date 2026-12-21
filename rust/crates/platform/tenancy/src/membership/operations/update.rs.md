# Ownership

This file owns update for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:594](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L594).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 594 specifies src/membership/operations/update.rs.

Required behavior: Use current expected revision and apply only approved fields; profile changes never rewrite status or authority.

**File-specific invariant:** Membership update preserves stable ID and records successor revision separately; new role label cannot reuse old qualification.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
update for Tenancy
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

BK73-15 (NotRun): An authorized offline device stages profile/change data and receives a stale version during reconnect. Expected: Keep draft and exact original identity; revalidate profile, schema and current membership before activation.


---



### Revision 73: Update For Tenancy

**Planned; NotRun.** `src/membership/operations/update.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 594.

Use current expected revision and apply only approved fields; profile changes never rewrite status or authority.

Acceptance: BK73-15 (NotRun): An authorized offline device stages profile/change data and receives a stale version during reconnect. Expected: Keep draft and exact original identity; revalidate profile, schema and current membership before activation.

**File-specific proposed acceptance (NotRun):** Two fabricated updates refer to same membership ID with revisions R1/R2, R2 changed role and no fresh qualification. Retain R1 history and R2 unqualified.

Original acceptance trace: `BK73-15`. This is design qualification only; execution and owner acceptance remain NotRun.
