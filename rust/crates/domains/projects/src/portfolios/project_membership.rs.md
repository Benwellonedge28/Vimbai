<!-- Project Membership; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `portfolios::project_membership` contract within Projects: Record exact membership interval and avoid double-counting work reached indirectly through a programme. The planned target `src/portfolios/project_membership.rs` is declared in its pinned owner design, line 2268.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Record exact membership interval and avoid double-counting work reached indirectly through a programme. For this family, decision, planned allocation and owner-confirmed funding are not interchangeable. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
verified initiatives, constraints and strategy criteria
   ↓
Project Membership
   ↓
portfolio decision and reporting clients
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Stream comparable records or use a pinned authorized page. If a budget is exhausted, return continuation and exact coverage without publishing a partial total as complete.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Read authorized projections under a consistent cut; propagate cancellation before publication without losing staged evidence. Never hold a write lock across remote owner calls.

# Errors

Use stable typed states including IncomparableScore / UnresolvedConstraint. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: portfolio_id, cut, scoring_edition, member_refs. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

**Proposed; NotRun.** Original suite case: The same project is in a portfolio directly and via an authorized programme. One accepted fact contributes once at a consistent period; a proposed funding decision provides zero authority for a new commitment. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Record exact membership interval and avoid double-counting work reached indirectly through a programme.
