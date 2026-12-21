# overhead_absorption.rs design contract

**Contract:** TRUST8-064 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/overhead_absorption.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Distinguish applied and incurred overhead then compare exact matched period, currency and driver.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OverheadBasisMismatch refuses unaligned difference. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-064-A1

Applied 18 and incurred 20 at same cut yield 2 underabsorbed without ledger effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Keep undefined cost basis distinct from zero

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `ea00bf4ad2a0d917eee7743a112839040d45dbbc`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Costing calculation owner

**Typed input and preconditions:** BudgetOverhead, exact base units, method, scope and precision; pinned legacy rate may display zero for absent basis..

**Required result:** QualifiedRate uses explicit unit and nonzero basis; expose NoBasis or Invalid separately.

**Failure/no-effect boundary:** No stock value or journal from zero or unavailable denominator.

**Acceptance cases (NotRun):**

- B113-21-A: USD65 per 8 approved hours yields exact USD8.125/hour.
- B113-21-B: Zero hours returns NoBasis on qualified path and compatibility output preserved.


## Overhead rate and actual absorption differ

### Ownership

This file owns typed capacity-based rate and qualified applied cost.

### Does not own

This file does not own declaring activity, replacing evidence or posting.

### Invariants

Legacy base_rate records budgeted overhead in analysis and applied amount is independently computed by a caller. Qualified base binds complete comparable capacity. Observed applied overhead uses its own measured activity; zero denominator never provides a rate.

### Integration

~~~text
Approved overhead basis and activity
   ↓
Overhead rate and actual absorption differ
   ↓
Estimated and observed Costing views
~~~

### Scalability

Page scoped centres and activity coverage.

### Determinism

Pin exact quantity units, edition and effective cut.

### Resource safety

Use exact Money and checked compatible units.

### Errors

UndefinedCapacity, CoverageIncomplete, DriverUnitMismatch.

### Serialization

Basis and rate/denominator, measured application and separate coverage.

### Testing

**Proposed; NotRun.** 84000/28000 machine hours gives 3/hour; at 28000 observed absorbs 84000; zero hours has no rate.


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the overhead absorption module surface contract for Costing `overhead_absorption`. Planned target `src/overhead_absorption/mod.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 937.

Future planned module rust/crates/domains/costing/src/overhead_absorption/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../COSTING-DESIGN.md) line 937.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Keep denominator unit, actual and practical capacity, rate revision and exact amount together. Zero capacity is not a zero rate; a true zero numerator over positive capacity can produce zero. Fixed overhead treatment depends on the selected method and never mutates source costs. Declare only these mapped child interfaces: `absorbed_overhead.rs`, `absorption_base.rs`, `absorption_policy.rs`, `absorption_rate.rs`, `absorption_rate_registry.rs`, `absorption_rate_revision.rs`, `overhead_pool.rs`, `rates/`, `reconciliation/`, `unabsorbed_overhead.rs`. Registration does not execute work. The [current flat Rust module](overhead_absorption.rs) must remain the only root until an atomic layout migration. Implement children under it first; activating `src/overhead_absorption/mod.rs` alongside the flat root is invalid. Preserve all public exports and fixtures during any later move.

Reconciliation rule: The flat overhead absorption source remains active; the planned facade retains source pool, driver, rate and supplied result as independently versioned references. Exact direct child designs: `absorbed_overhead.rs.md`, `absorption_base.rs.md`, `absorption_policy.rs.md`, `absorption_rate.rs.md`, `absorption_rate_registry.rs.md`, `absorption_rate_revision.rs.md`, `overhead_pool.rs.md`, `rates/mod.rs.md`, `reconciliation/mod.rs.md`, `unabsorbed_overhead.rs.md`.

# Integration

```text
cost pool and capacity/currency evidence
   ↓
overhead absorption module surface
   ↓
qualified costing snapshots
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate overhead absorption module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`UndefinedRate`, `IncompatibleUnit`, `UnqualifiedCapacity`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolId`, `CapacityObservation`, `CapacityUnit`, `MethodRevision`, `ExactRate`, `AbsorbedAmount`, `Variance`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Fixture pool P1 has approved rate R1 but no result, P2 has result R2; ten child contracts preserve each scope and no inferred allocation.

Use [F](../COSTING-ACCEPTANCE-149.md#f) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
