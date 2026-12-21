# Ownership

This file owns machine hours for departmental.

Exact planned placement: [pinned master](../../../DEPARTMENTAL-DESIGN.md) at source line 1680; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own payroll authority, direct access grants, cost calculation primitives or ledger posting.

# Invariants

Planned module, absent at the pin. DEPARTMENTAL-DESIGN.md line 1680 specifies src/allocation_drivers/equipment/machine_hours.rs.

Required behavior: Use verified exact hours and machine assignment, not projected maintenance availability.

Reconciliation rule: A supplied clerical office-printer usage-duration descriptor preserves exact quantity, unit, source edition and asset record identity without calculating costs or operating equipment.

# Integration

```text
authorized department, cost or workforce evidence
   ↓
machine hours for departmental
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

Historical case `HD84-09` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1848; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Toy office printer record P1 has reported 3 hours from source S2 edition 1; read exactly 3 hours and S2 with no inferred allocation.

HD84-09 (NotRun): Allocate USD 120 by headcount 3:1 over a verified workforce cut. Expected: Result 90/30, not equal 60/60; original source and basis reproducible. HD84-10 (NotRun): Compare complete verified zero driver input with missing driver source. Expected: First report undefined denominator or explicit authorized fallback; second reports incomplete, not an invented equal split.


---



### Revision 84: machine hours for departmental

**Planned; NotRun.** See [DEPARTMENTAL-DESIGN.md](../../../DEPARTMENTAL-DESIGN.md), pinned blob `4f96136da4eea0c107f31b6646a71d3ad2ab4791`, line 1680.

Use verified exact hours and machine assignment, not projected maintenance availability.

Acceptance: HD84-09 (NotRun): Allocate USD 120 by headcount 3:1 over a verified workforce cut. Expected: Result 90/30, not equal 60/60; original source and basis reproducible. HD84-10 (NotRun): Compare complete verified zero driver input with missing driver source. Expected: First report undefined denominator or explicit authorized fallback; second reports incomplete, not an invented equal split.
