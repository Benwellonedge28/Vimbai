# Ownership

This file owns the planned ownership integration · mod contract for pension ownership and interest reference metadata. It corresponds exactly to `src/ownership_integration/mod.rs` in [rust/crates/domains/pensions/PENSIONS-DESIGN.md:1488](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L1488), governed by the owner's [related boundary at line 1499](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L1499). This prerequisite is new design only.

# Does not own

This file does not own member identity, actual approvals or authorization, legal determinations, payroll withholding, account custody, actuarial calculations, investment management, Audit opinions, payment, posting, transfer or settlement execution. These remain with the external authoritative owners; this contract stores or projects scoped evidence only. No real personal details are required.

# Invariants

Expose eight exact ownership reference interfaces; member entitlement, beneficial interest, legal ownership and custody are distinct externally supplied records. Direct owner-local children: `beneficial_interest.rs.md`, `collective_interest.rs.md`, `custody_relationship.rs.md`, `legal_ownership_reference.rs.md`, `member_interest.rs.md`, `nominee_reference.rs.md`, `ownership_reconciliation.rs.md`, `trust_asset_reference.rs.md`. Retain the original scoped reference, source edition and explicit qualification state. A request, acknowledgement, approved evidence and independently verified effect are distinct.

# Integration

```text
supplied scoped scheme and independently owned pension evidence
   ↓
ownership integration · mod record or facade
   ↓
pension administrative evidence and qualified downstream projection
```

The consumer obtains typed references and status metadata, not authority or a financial effect. No source mutation is performed by an import or projection.

# Scalability

No semantic limit is imposed on eligible scoped pension evidence. Page by stable scheme and original record identity; apply configured work and resource budgets, expose incomplete status, and retain confirmed prior results.

# Determinism

Pin scheme scope, original operation, source cut, evidence revision, and explicit currency/unit for any externally supplied amount. Preserve exact order and qualification on replay; different source references are not equivalent merely because totals match.

# Resource safety

Safe Rust only. Use bounded allocation and cancellable reads; preserve historical originals. No real member data, external contacts, financial movement, approval execution or ledger posting in this contract or its synthetic acceptance.

# Errors

Distinguish missing evidence, mismatched scope or revision, unsupported mapping and resource exhaustion. Preserve qualified history; unresolved status cannot be reported as completed, authorized or verified. No protected member contents in diagnostics.

# Serialization

Version the scoped scheme ID, original record ID, evidence owner/reference, source and contract revisions, qualification status and explicit absent/unknown fields. Use Common exact Money/unit types for any supplied quantities, never substitute a currency, value or owner receipt.

# Testing

**New prerequisite acceptance (NotRun):** Toy asset A3 has collective interest and custody pointers, but no legal ownership reference; catalogue preserves known pointers and unknown title rather than claiming ownership.

Owner acceptance context: `rust/crates/domains/pensions/PENSIONS-ACCEPTANCE-164.md#p08`. The existing owner case remains proposed and is not execution evidence for this prerequisite. Static verification covers exact path, owner context, ten-section structure and dependency closure; runtime and owner acceptance remain NotRun.
