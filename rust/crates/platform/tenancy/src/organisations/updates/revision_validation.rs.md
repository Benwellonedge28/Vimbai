# Ownership

This file owns revision validation for Tenancy.

Exact planned location: [pinned master](../../../TENANCY-DESIGN.md) line 438; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 438 specifies src/organisations/updates/revision_validation.rs.

Required behavior: Compare current revision plus authorized action exactness; reject stale requests rather than overwriting associations.

Reconciliation rule: Revision validation observation records expected and observed versions without advancing the current revision.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
revision validation for Tenancy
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

Historical named case `BK73-15` (NotRun), verified [catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1612.

File-specific proposed acceptance (NotRun): Synthetic record expects V3 and observed V2; output mismatch references both and no accepted update.

BK73-15 (NotRun): An authorized offline device stages profile/change data and receives a stale version during reconnect. Expected: Keep draft and exact original identity; revalidate profile, schema and current membership before activation.


---



### Revision 73: Revision Validation For Tenancy

**Planned; NotRun.** `src/organisations/updates/revision_validation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 438.

Compare current revision plus authorized action exactness; reject stale requests rather than overwriting associations.

Acceptance: BK73-15 (NotRun): An authorized offline device stages profile/change data and receives a stale version during reconnect. Expected: Keep draft and exact original identity; revalidate profile, schema and current membership before activation.
