# Ownership

This file owns the proposed `portfolios::mod` contract within Projects: Expose portfolio governance and optional comparisons without posting or automatic allocation.

Exact planned location: [pinned master](../../PROJECTS-DESIGN.md) line 2262; design only, not implementation or execution evidence.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Expose portfolio governance and optional comparisons without posting or automatic allocation. For this family, decision, planned allocation and owner-confirmed funding are not interchangeable. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

Reconciliation rule: Portfolio aggregation retains member project scope and as-of cut, not just totals. Exact direct child contracts: `budget_reference.rs`, `initiative_reference.rs`, `investment_appraisal_reference.rs`, `portfolio.rs`, `portfolio_balance.rs`, `portfolio_constraint.rs`, `portfolio_objective.rs`, `portfolio_performance.rs`, `portfolio_reconciliation.rs`, `portfolio_register.rs`, `portfolio_review.rs`, `portfolio_scenario.rs`, `prioritisation.rs`, `programme_membership.rs`, `project_membership.rs`, `project_selection.rs`, `resource_allocation_plan.rs`, `risk_exposure_reference.rs`, `scoring_policy.rs`, `selection_criteria.rs`, `strategic_alignment.rs`.

# Integration

```text
verified initiatives, constraints and strategy criteria
   ↓
portfolios::mod
   ↓
portfolio decision and reporting clients
```

Proposed input: `PortfolioReviewInput`; result: `PortfolioDecisionOrProjection`. Resolve current scoped authority and applicability before mutation, publication or exchange.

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

File-specific proposed acceptance (NotRun): Two portfolios of equal totals contain different members; report selection differences.

Acceptance [M08](../../PROJECTS-PERFORMANCE-AND-INTEGRATION-ACCEPTANCE-115.md#m08) is **NotRun**. Apply the named fixture to this boundary, assert the module-specific rule above, then replay under the same input edition and verify no non-owner effect was created.
