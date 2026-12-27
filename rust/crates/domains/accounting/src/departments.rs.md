# departments.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Departments, and shared costs divided over them.

| Rule | Where it is tested |
| --- | --- |
| A run is kept, and the next one takes its place. Until 2026-12-27 a run deleted its own results as soon as it had written them | `a_run_is_kept_and_the_next_one_takes_its_place` |
| A pool is shared by headcount, revenue, expenses or in equal parts, and the shares add up to the pool to the last cent. Headcount and expenses used to give equal parts whatever the figures | `a_pool_is_shared_by_headcount_to_the_last_cent`, `a_pool_is_shared_by_the_revenue_or_the_expenses_it_is_given` and `a_pool_nobody_gave_a_basis_is_shared_in_equal_parts` |
| When a figure is missing, or all are zero, nothing is shared: the pool stays open, the whole of it is unallocated, and the missing figure is named | `nothing_is_shared_while_a_figure_is_missing_or_all_are_nothing` |
| An excluded department takes no part, and an unknown basis is refused | `an_excluded_department_takes_no_part_and_an_unknown_basis_is_refused` |
| A department that is changed keeps its id, what was allocated to it, and every field that was not sent | `a_renamed_department_keeps_its_id_and_what_was_allocated_to_it` |
| A budget variance is the budget less what was spent. It was the budget less revenue | `a_renamed_department_keeps_its_id_and_what_was_allocated_to_it` |
| A report counts the costs allocated for its own period | `a_department_is_charged_only_for_the_period_that_was_asked_about` |
| A figure nobody gave is null and named | `figures_nobody_gave_are_named_and_are_not_nothing` |
| Several departments are compared each with its own figures (`revenue_by_department` and so on), and the best comes first. They all had the same figure before | `departments_are_compared_each_with_its_own_figures_and_the_best_comes_first` |

**Contract:** TRUST7-040 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/departments.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Allocate exact amounts by scoped effective mapping with independently distinguishable unallocated remainder.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

DepartmentAllocationUnbalanced prevents silent truncation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-040-A1

Allocation 99 against 100 produces explicit 1 unresolved, not invented row. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Department allocation keyed by stable identities

### Ownership

This file owns reproducible Accounting allocation basis and residual coverage.

### Does not own

This file does not own department lifecycle, cost source ownership or authorizing postings.

### Invariants

Keep legacy allocation views. Qualified allocation binds pool revision, exact driver units, stable department IDs and cutoff. Rename changes display only; split/reorganization cannot implicitly remap prior accepted allocation. Unknown driver or zero measured basis leaves unassigned value explicit. Receipt proof and pool conservation are independently required.

### Integration

~~~text
Approved pool, exact drivers and Departmental identity snapshot
   ↓
Department allocation keyed by stable identities
   ↓
Cost reporting and Accounting intake
~~~

### Scalability

Stream driver data with a frozen complete population and scoped capacity; measure residual at end of each cut.

### Determinism

Pin target IDs and residual ordering; sort changes or renamed labels cannot change the result.

### Resource safety

Require exact Money and scoped approval; never distribute on missing evidence.

### Errors

DriverEvidenceMissing, BasisUndefined, PoolAllocationConflict.

### Serialization

Pool/revision and target stable IDs, exact drivers, allocated and residual amounts, receipt refs.

### Testing

**Proposed; NotRun.** Allocate USD 100 by 60/40. Renaming department 1 leaves USD 60 pinned to its ID; missing pool evidence cannot create another USD 60.
