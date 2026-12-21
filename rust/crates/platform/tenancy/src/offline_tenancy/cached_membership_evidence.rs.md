# Ownership

This file owns cached membership evidence for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:1182](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L1182).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 1182 specifies src/offline_tenancy/cached_membership_evidence.rs.

Required behavior: Expose cache cut and qualifier, never claim connectivity-time current authority while offline.

**File-specific invariant:** Cached offline membership evidence preserves its source revision and freshness independently of current qualifying owner state. Cached active state never guarantees current authority.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
cached membership evidence for Tenancy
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



### Revision 73: Cached Membership Evidence For Tenancy

**Planned; NotRun.** `src/offline_tenancy/cached_membership_evidence.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 1182.

Expose cache cut and qualifier, never claim connectivity-time current authority while offline.

Acceptance: BK73-15 (NotRun): An authorized offline device stages profile/change data and receives a stale version during reconnect. Expected: Keep draft and exact original identity; revalidate profile, schema and current membership before activation.

**File-specific proposed acceptance (NotRun):** A toy cache says active E1, external current record E2 revoked. Preserve historical cache reference, current protected eligibility unresolved/refused, no new access.

Original acceptance trace: `BK73-15`. This is design qualification only; execution and owner acceptance remain NotRun.
