# Ownership

This file owns membership freshness for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:903](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L903).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 903 specifies src/access_resolution/evidence/membership_freshness.rs.

Required behavior: Check current evidence against expiry/revocation data or remain indeterminate.

**File-specific invariant:** Membership qualification binds exact revision and observed currency of membership record; stale cached evidence never supplies new protected authorization.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
membership freshness for Tenancy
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



### Revision 73: Membership Freshness For Tenancy

**Planned; NotRun.** `src/access_resolution/evidence/membership_freshness.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 903.

Check current evidence against expiry/revocation data or remain indeterminate.

Acceptance: BK73-15 (NotRun): An authorized offline device stages profile/change data and receives a stale version during reconnect. Expected: Keep draft and exact original identity; revalidate profile, schema and current membership before activation.

**File-specific proposed acceptance (NotRun):** Two synthetic cache entries name same membership ID E1/E2; owner reports E2 changed and cache is E1. Keep E1 historic and fresh qualification unresolved/refused, no protected access.

Original acceptance trace: `BK73-15`. This is design qualification only; execution and owner acceptance remain NotRun.
