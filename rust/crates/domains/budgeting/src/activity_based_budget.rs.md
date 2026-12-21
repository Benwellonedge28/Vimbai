# activity_based_budget.rs design contract

**Contract:** TRUST8-051 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/activity_based_budget.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind activity units and approved rate edition to exact plan inputs and driver provenance.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ActivityUnitMismatch withholds proposed result. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-051-A1

10 hours at 3 per hour gives 30; item quantity cannot fill time driver. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Activity approval binds exact budget edition

### Ownership

This file owns approval evidence over immutable scoped basis.

### Does not own

This file does not own granting permissions, posting or editing Accounting.

### Invariants

Legacy approval matches ID then status. Qualified gate pins driver evidence, amount, dimension and exact edition. Changed amount/driver needs successor approval; old report and approval are never upgraded in place.

### Integration

~~~text
Approved basis and scoped reviewer proof
   ↓
Activity approval binds exact budget edition
   ↓
Budget readiness view
~~~

### Scalability

Page full immutable line manifest.

### Determinism

Pin edition and approval cut.

### Resource safety

Conditional publish before changing active pointer.

### Errors

BudgetRevisionChanged, DecisionScopeMismatch, BasisMissing.

### Serialization

Budget edition, driver set and separate approval status.

### Testing

**Proposed; NotRun.** R1 USD100 approval cannot qualify R2 USD101; original remains.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the activity based budget module surface contract for Budgeting `activity_based_budget`. The planned target `src/activity_based_budget/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 926.

The future planned module rust/crates/domains/budgeting/src/activity_based_budget/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 926.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Preserve exact allocation conservation per currency and explicit residual. Validate denominator units and zero basis; distinguish proposal, eligibility and approved allocation. A chosen plan does not commit stock, staff or cash. Expose declared child interfaces: `activity_budget.rs`, `activity_cost_rate.rs`, `activity_hierarchy.rs`, `activity_reference.rs`, `activity_registry.rs`, `calculation/`, `capacity/`, `cost_pool_reference.rs`, `drivers/`. Importing them does not authorize a mutation. Keep the [existing flat module](activity_based_budget.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The planned activity-based budget facade preserves versioned activity, cost-driver reference and supplied calculation-result metadata independently of approved budget or actuals. The current flat module remains the only implementation root until an independently reviewed atomic move; retain existing public imports and response semantics. Direct child designs (not source): [activity_budget.rs.md](activity_based_budget/activity_budget.rs.md), [activity_cost_rate.rs.md](activity_based_budget/activity_cost_rate.rs.md), [activity_hierarchy.rs.md](activity_based_budget/activity_hierarchy.rs.md), [activity_reference.rs.md](activity_based_budget/activity_reference.rs.md), [activity_registry.rs.md](activity_based_budget/activity_registry.rs.md), [mod.rs.md](activity_based_budget/calculation/mod.rs.md), [mod.rs.md](activity_based_budget/capacity/mod.rs.md), [cost_pool_reference.rs.md](activity_based_budget/cost_pool_reference.rs.md), [mod.rs.md](activity_based_budget/drivers/mod.rs.md).

# Integration

```text
qualified plan, drivers, resource limits and evaluation criteria
   ↓
activity based budget module surface
   ↓
budgeted allocations and independent approval
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible activity based budget module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidDriver`, `UndefinedBasis`, `ConservationMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `AllocationId`, `DriverId`, `DriverEdition`, `MeasureUnit`, `Amount`, `Currency`, `Residual`, `ProposalState`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Inert compatibility fixture: activity A1 carries source driver D1 edition 2 and proposal B2, with actual outcome absent. Compare historical flat-module interface shape to future facade fixture, retain A1/D1/B2 and observed result missing; no posting or budget mutation. Verify exact named child design inventory before any migration.


Apply [D](../BUDGETING-ACCEPTANCE-154.md#d) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
