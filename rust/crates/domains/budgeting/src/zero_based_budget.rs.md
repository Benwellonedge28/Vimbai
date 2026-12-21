# zero_based_budget.rs design contract

**Contract:** TRUST8-057 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/zero_based_budget.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Start new plan with no implicit carry-forward and require rationale and approval for each adoption.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetJustificationMissing prevents adoption. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-057-A1

Prior-year 100 remains historic; unproposed current line has no authorized amount. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Versioned zero-based package contents

### Ownership

This file owns Versioned zero-based package contents as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Adding an item recomputes totals from the package items. The qualified package must separate draft successor and prior reviewed revision, and use source identity to suppress a replay.

### Integration

~~~text
Budgeting owner evidence
   ↓
Versioned zero-based package contents
   ↓
Versioned zero-based package contents consumer with a pinned Book scope
~~~

### Scalability

Admit bounded source rows and exact-unit work before processing; keep explicit incomplete coverage

### Determinism

Pin scope, policy version and source ordering; original source IDs survive replay

### Resource safety

Use checked arithmetic and cancellation without partial qualified publication

### Errors

Missing or mismatched evidence yields a typed unresolved state without downstream business effects

### Serialization

Version amount, currency, unit, snapshot and provenance separately from compatibility presentation

### Testing

**Proposed; NotRun.** Approved package revision 1 has USD30. Add a USD20 item to draft revision 2 and retry using original ID. New draft total stays USD50; old approved revision remains USD30 and does not approve its successor.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the zero based budget module surface contract for Budgeting `zero_based_budget`. The planned target `src/zero_based_budget/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 970.

The future planned module rust/crates/domains/budgeting/src/zero_based_budget/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 970.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Expose declared child interfaces: `alternative_option.rs`, `decision_package.rs`, `decision_package_item.rs`, `evaluation/`, `expenditure_justification.rs`, `minimum_service_requirement.rs`, `prioritisation/`, `selection/`, `service_level.rs`, `zero_based_budget.rs`. Importing them does not authorize a mutation. Keep the [existing flat module](zero_based_budget.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: A zero-based budget facade retains supplied proposal and justification document revisions independently from any approval or actual budget amount. Existing flat module remains only active implementation root until reviewed, compatibility-tested atomic move. Direct child designs (not source): [alternative_option.rs.md](zero_based_budget/alternative_option.rs.md), [decision_package.rs.md](zero_based_budget/decision_package.rs.md), [decision_package_item.rs.md](zero_based_budget/decision_package_item.rs.md), [mod.rs.md](zero_based_budget/evaluation/mod.rs.md), [expenditure_justification.rs.md](zero_based_budget/expenditure_justification.rs.md), [minimum_service_requirement.rs.md](zero_based_budget/minimum_service_requirement.rs.md), [mod.rs.md](zero_based_budget/prioritisation/mod.rs.md), [mod.rs.md](zero_based_budget/selection/mod.rs.md), [service_level.rs.md](zero_based_budget/service_level.rs.md), [zero_based_budget.rs.md](zero_based_budget/zero_based_budget.rs.md).

# Integration

```text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
zero based budget module surface
   ↓
budgeted allocations and independent approval
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible zero based budget module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy record B1 revision 2 references justification J1 and has no review or applied receipt. Compare existing and future facade record descriptors for B1/J1 and absent review/application, unchanged caller-facing shape and no budget mutation.


Apply [D](../BUDGETING-ACCEPTANCE-154.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
