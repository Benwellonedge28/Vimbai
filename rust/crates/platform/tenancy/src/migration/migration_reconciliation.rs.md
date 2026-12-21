# Ownership

This file owns migration reconciliation for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 1429; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 1429 specifies src/migration/migration_reconciliation.rs.

Required behavior: Compare exact institution, Book, profile, membership and authority links, not only equal portal/record counts.

Reconciliation rule: Migration reconciliation compares each original record identity and explicit taxonomy revision, not count alone.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
migration reconciliation for Tenancy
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

File-specific proposed acceptance (NotRun): Two synthetic archives each contain two IDs but differ in one ID and profile version; report exact mismatch and leave prior history intact.

BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.


---



### Revision 73: Migration Reconciliation For Tenancy

**Planned; NotRun.** `src/migration/migration_reconciliation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 1429.

Compare exact institution, Book, profile, membership and authority links, not only equal portal/record counts.

Acceptance: BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.
