# departments.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Departments, and shared costs divided over them.

| Rule | Where it is tested |
| --- | --- |
| A new run replaces every line of the run before it | Not tested in this file; the reading itself is tested in the database part |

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
