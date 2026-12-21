# Ownership

This file owns tenant validation for Tenancy.

Exact owning design pin: [rust/crates/platform/tenancy/TENANCY-DESIGN.md:369](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/platform/tenancy/TENANCY-DESIGN.md#L369).

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 369 specifies src/tenants/tenant_validation.rs.

Required behavior: Verify scope relationship and version before publishing, even if source entity counts match.

**File-specific invariant:** Tenant validation checks exact identity and associated revision; equal titles or restored record counts cannot prove matching scope or eligible association.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
tenant validation for Tenancy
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

BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.


---



### Revision 73: Tenant Validation For Tenancy

**Planned; NotRun.** `src/tenants/tenant_validation.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 369.

Verify scope relationship and version before publishing, even if source entity counts match.

Acceptance: BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.

**File-specific proposed acceptance (NotRun):** Toy tenant snapshot contains one Book reference belonging to different tenant despite same title/count. Reject qualification and preserve existing association.

Original acceptance trace: `BK73-14`. This is design qualification only; execution and owner acceptance remain NotRun.
