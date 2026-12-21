# Ownership

This file owns association reference for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 751; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 751 specifies src/book_associations/association_reference.rs.

Required behavior: Pin structural link ID and source/target canonical IDs independent from displayed label or profile.

Reconciliation rule: Reference identity includes link ID and both independent canonical endpoint IDs; profile labels are only presentation.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
association reference for Tenancy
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

Historical named case `BK73-14` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1611.

File-specific proposed acceptance (NotRun): Links L1 and L2 share display title but have distinct target IDs O1 and O2; decode preserves each link and exact endpoints.

BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.


---



### Revision 73: Association Reference For Tenancy

**Planned; NotRun.** `src/book_associations/association_reference.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 751.

Pin structural link ID and source/target canonical IDs independent from displayed label or profile.

Acceptance: BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.
