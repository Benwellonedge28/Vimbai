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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/costing/src/overhead_absorption.rs` to the master-planned future façade `rust/crates/domains/costing/src/overhead_absorption/mod.rs` (master `rust/crates/domains/costing/COSTING-DESIGN.md:937`). The current flat module remains the single active implementation. Current source SHA-256: `d4963cc21a0f468aede340352049c66194f3e2c12fa02e92c450430c8c481bd4`, predecessor design SHA-256: `833ddee03d05c8805d1429e24ed6129d6ee492c29bcde1e7466c78e5733f3539`. The current owner contract describes: Distinguish applied and incurred overhead then compare exact matched period, currency and driver.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 8 of 8 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `overhead_absorption.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_rate` (L118), `base_rate` (L196), `blanket_rate` (L241), `absorbed_overhead` (L278), `rates` (L293), `analyses` (L310).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
overhead_absorption flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`overhead_pool.rs.md`](overhead_absorption/overhead_pool.rs.md) (SHA-256 `8fec8a1fc1e3d3a4decf546f10e2d6d0b2491a134696e290ff195776851bb105`).
- [`absorption_rate.rs.md`](overhead_absorption/absorption_rate.rs.md) (SHA-256 `c6cd5429bc3eafd95c47e43f0638ad688a6a96cabc7775edc8ac7372738825e5`).
- [`absorption_base.rs.md`](overhead_absorption/absorption_base.rs.md) (SHA-256 `3f04b118d9cf19be4e1fb19d4529c12a69dcab3be5729f503b54e622919ac869`).
- [`absorption_policy.rs.md`](overhead_absorption/absorption_policy.rs.md) (SHA-256 `e9e6e594737f8454e37eea406c2b45017548ac3c5f1e785e8ee509cf2e4f44e8`).
- [`absorption_rate_registry.rs.md`](overhead_absorption/absorption_rate_registry.rs.md) (SHA-256 `65484eeda81bd1464366c9e7c9fdf15e965dabd108be7d370c2dd914d9428937`).
- [`absorption_rate_revision.rs.md`](overhead_absorption/absorption_rate_revision.rs.md) (SHA-256 `97ab39838341cf9d918322d28dd15d030db8064c5cc7e014259a1490567c4007`).
- [`absorbed_overhead.rs.md`](overhead_absorption/absorbed_overhead.rs.md) (SHA-256 `1909e41017dd460a5b5a277ee3154a6f6b1bd7f19c4ce98b14cf71163a2aaa59`).
- [`unabsorbed_overhead.rs.md`](overhead_absorption/unabsorbed_overhead.rs.md) (SHA-256 `af3a89b3771c5c96108718d22c5478a04d5315652436de61b6c2a8105b035875`).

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

**Proposed EXT142-FACADE-5308 (NotRun).** Compare the pinned `create_rate` declaration at source line 118 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_rate_is_the_overhead_of_a_century_split_three_ways`, `a_base_of_zero_absorbs_nothing_rather_than_dividing_by_it`, `each_base_answers_under_its_own_name_and_records_the_calculation`, `a_base_cost_the_caller_did_not_supply_is_refused_not_treated_as_zero`, `a_blanket_rate_is_one_rate_for_the_whole_factory`, `absorbed_overhead_is_the_activity_times_the_rate_and_nothing_is_stored`, `rates_and_analyses_are_listed_within_the_callers_book` No source migration, build, or runtime acceptance was performed.
