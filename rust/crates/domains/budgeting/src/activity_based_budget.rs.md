# activity_based_budget.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A budget built from activities.

| Rule | Where it is tested |
| --- | --- |
| Every activity is found | Not tested in this file; the reading itself is tested in the database part |
| A rate that cannot be read is an error | Not tested in this file; `amount_on` itself is tested in the database part |
| Amounts are read and changed in the money the Book keeps now | No test of its own yet; tested in `rust/crates/platform/books/src/configuration/figures.rs` |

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/budgeting/src/activity_based_budget.rs` to the master-planned future façade `rust/crates/domains/budgeting/src/activity_based_budget/mod.rs` (master `rust/crates/domains/budgeting/BUDGETING-DESIGN.md:926`). The current flat module remains the single active implementation. Current source SHA-256: `52f8068d2deae488b9c54a29faccd60e0f338ab0a658dcf24781b17ec574e0c3`, predecessor design SHA-256: `2b2b28088b43db5c866da1edb095d54c0e58041e51eccdaf3587197d1fd1bf7c`. The current owner contract describes: Bind activity units and approved rate edition to exact plan inputs and driver provenance.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 6 of 6 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `activity_based_budget.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `define_activity` (L30), `list_activities` (L55), `create_budget` (L65), `list_budgets` (L124), `get_budget` (L152), `approve_budget` (L161).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
activity_based_budget flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`activity_budget.rs.md`](activity_based_budget/activity_budget.rs.md) (SHA-256 `61df8123611948644c0ee1a6ab3bae9d57a8692af5e25eab054a848e9eaebc44`).
- [`activity_reference.rs.md`](activity_based_budget/activity_reference.rs.md) (SHA-256 `0f8dfcc308409102ee987f1219588f914cbb012350d2d7dd74a25f003227f472`).
- [`activity_registry.rs.md`](activity_based_budget/activity_registry.rs.md) (SHA-256 `c6f6d5c402624ead63eb9751b00cb33d0d53b35836a4dcb35301a67282752508`).
- [`activity_hierarchy.rs.md`](activity_based_budget/activity_hierarchy.rs.md) (SHA-256 `9b78cdbffb77e96ec440359e0f41cae8883ad867b41d9e7b6f0565334d6a04c2`).
- [`cost_pool_reference.rs.md`](activity_based_budget/cost_pool_reference.rs.md) (SHA-256 `e03ff52a9b44bcacd51d4d56cacb11d4f1001172c062d02e35dddd994071f8b0`).
- [`activity_cost_rate.rs.md`](activity_based_budget/activity_cost_rate.rs.md) (SHA-256 `ca9a15d2b05a25bc16a86285ab4982cb30427b613d8d8b5e214467e70129dbbd`).

# Scalability

No semantic limit is imposed on valid module records or calls by this façade mapping. Existing observed physical budgets remain compatibility evidence rather than new semantic requirements; configurable work budgets, checked arithmetic and explicit incompleteness must preserve the module-specific child semantics.

# Determinism

Pin the existing source and contract revision, child digest set, caller inputs and owner outcome evidence before comparing a future façade. Maintain stable interface names and exact scoped operation identities; no arrival-order tie-break or silent default may change an existing meaning.

# Resource safety

Use only Safe Rust for future implementation. Keep the current module and linked owned child contracts unchanged during this documentary handoff. No active refactor, source move, backend change, external effect or operations are part of this specification. Run a separate dependency/build and resource-safety review before switching any module registration.

# Errors

Report missing child, unresolved existing export, changed signature, ambiguous route, conflicting owner or unavailable qualification separately. Do not treat a missing implementation or incomplete test as success. Keep the existing path selected if any future migration prerequisite remains unresolved.

# Serialization

The documentary façade mapping binds `current_source_path`, `source_sha256`, `planned_facade_path`, exact direct-child path/digest records, and versioned compatibility evidence. The future implementation must maintain existing wire/data representations until an explicitly reviewed versioned transition; no schema change is implied by moving declarations.

# Testing

**Proposed EXT142-FACADE-4674 (NotRun).** Compare the pinned `define_activity` declaration at source line 30 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `an_activity_is_defined_with_the_rate_it_is_measured_by`, `a_budget_prices_each_line_at_the_activity_rate_and_totals_the_lines`, `a_line_naming_an_activity_the_caller_does_not_hold_is_refused_by_name`, `approving_a_budget_marks_it_approved_and_leaves_the_figures_alone`, `a_budget_the_caller_does_not_hold_is_a_miss`, `the_listing_filters_by_status_when_asked` No source migration, build, or runtime acceptance was performed.
