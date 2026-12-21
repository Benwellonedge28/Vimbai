<!-- Project selection; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `portfolios::project_selection` contract within Projects: Emit selection decision after approval; selection is not allocation or funding approval. The pinned owner design declares `src/portfolios/project_selection.rs` at line 2270.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

A portfolio ranking uses an exact input cut and stated criteria; ranking does not approve projects or reserve funds. Emit selection decision after approval; selection is not allocation or funding approval. For this family, decision, planned allocation and owner-confirmed funding are not interchangeable. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
verified initiatives, constraints and strategy criteria
   ↓
Project selection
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

**Proposed; NotRun.** Archived integration scenario: NotRun. The same project is in a portfolio directly and via an authorized programme. One accepted fact contributes once at a consistent period; a proposed funding decision provides zero authority for a new commitment. Isolated module check: Two same-score proposals at the same cut have stable project IDs and ordered ties. A separate missing benefit estimate produces incomplete coverage rather than zero or automatic rejection.
