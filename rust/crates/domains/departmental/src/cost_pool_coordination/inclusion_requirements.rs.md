# Ownership

This file owns inclusion requirements for departmental.

Exact planned placement: [pinned master](../../DEPARTMENTAL-DESIGN.md) at source line 1719; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll authority, direct access grants, cost calculation primitives or ledger posting.

# Invariants

Planned module, absent at the pin. DEPARTMENTAL-DESIGN.md line 1719 specifies src/cost_pool_coordination/inclusion_requirements.rs.

Required behavior: Define qualified source costs and material available coverage independently of expected total.

Reconciliation rule: Retain supplied inclusion-list references, edition and distinct linked source identities, separate from any computed cost allocation.

# Integration

```text
authorized department, cost or workforce evidence
   ↓
inclusion requirements for departmental
   ↓
authorized cost attribution or structure consumer
```

# Scalability

No semantic limit is imposed on qualified records, native amounts or revisions. Use configurable budgets and stable cursors.

# Determinism

Freeze exact party, scope, source cut, currency and revisions. Equivalent replay cannot change monetary allocation.

# Resource safety

Use Safe Rust. Bound resource use, resume verified checkpoints and release transient state on cancellation.

# Errors

Distinguish invalid, unauthorized, partial, incomplete, conflicting and unknown outcomes. Never report unverified effects.

# Serialization

Use versioned exact native values and canonical scope, evidence and revision links. Minimize disclosed information.

# Testing

Historical case `HD84-09` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1848; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock inclusion record L1 refers to source IDs S1 and S2; preserve both within L1 without generating allocation or posting.

HD84-09 (NotRun): Allocate USD 120 by headcount 3:1 over a verified workforce cut. Expected: Result 90/30, not equal 60/60; original source and basis reproducible.


---



### Revision 84: inclusion requirements for departmental

**Planned; NotRun.** See [DEPARTMENTAL-DESIGN.md](../../DEPARTMENTAL-DESIGN.md), pinned blob `4f96136da4eea0c107f31b6646a71d3ad2ab4791`, line 1719.

Define qualified source costs and material available coverage independently of expected total.

Acceptance: HD84-09 (NotRun): Allocate USD 120 by headcount 3:1 over a verified workforce cut. Expected: Result 90/30, not equal 60/60; original source and basis reproducible.
