# Ownership

This file owns membership history for Tenancy.

Exact planned location: [pinned master](../../../TENANCY-DESIGN.md) line 605; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 605 specifies src/membership/queries/membership_history.rs.

Required behavior: Preserve relationship lineage with time and authoritative actor references under permitted disclosure.

Reconciliation rule: Historical read view preserves immutable row IDs and revision order, not an implied present authority.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
membership history for Tenancy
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

Historical named case `BK73-14` (NotRun), verified [catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1611.

File-specific proposed acceptance (NotRun): Rows M1/r2 and M1/r3 recorded in reverse input order; display exact qualified sequence with original revisions.

BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.


---



### Revision 73: Membership History For Tenancy

**Planned; NotRun.** `src/membership/queries/membership_history.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 605.

Preserve relationship lineage with time and authoritative actor references under permitted disclosure.

Acceptance: BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.
