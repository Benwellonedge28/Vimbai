# Ownership

This file owns the planned verification · mod contract for independent pension verification evidence references. It corresponds exactly to `src/verification/mod.rs` in [rust/crates/domains/pensions/PENSIONS-DESIGN.md:2362](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L2362), governed by the owner's [related boundary at line 2377](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/pensions/PENSIONS-DESIGN.md#L2377). This prerequisite is new design only.

# Does not own

This file does not own member identity, actual approvals or authorization, legal determinations, payroll withholding, account custody, actuarial calculations, investment management, Audit opinions, payment, posting, transfer or settlement execution. These remain with the external authoritative owners; this contract stores or projects scoped evidence only. No real personal details are required.

# Invariants

Expose ten verification contract types; comparison must bind each original source, method edition, scope and status, never auto-promote NotRun or infer financial authority. Direct owner-local children: `benefit_verification.rs.md`, `conformance_report.rs.md`, `contribution_verification.rs.md`, `entitlement_verification.rs.md`, `funding_verification.rs.md`, `historical_verification.rs.md`, `invariant_verification.rs.md`, `membership_verification.rs.md`, `reproducibility.rs.md`, `settlement_verification.rs.md`. Retain the original scoped reference, source edition and explicit qualification state. A request, acknowledgement, approved evidence and independently verified effect are distinct.

# Integration

```text
supplied scoped scheme and independently owned pension evidence
   ↓
verification · mod record or facade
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

**New prerequisite acceptance (NotRun):** Toy conformance bundle has distinct contribution Pass, settlement Blocked and historical NotRun; retain all three statuses, overall incomplete, no inferred posting.

Owner acceptance context: `rust/crates/domains/pensions/PENSIONS-ACCEPTANCE-164.md#p08`. The existing owner case remains proposed and is not execution evidence for this prerequisite. Static verification covers exact path, owner context, ten-section structure and dependency closure; runtime and owner acceptance remain NotRun.
