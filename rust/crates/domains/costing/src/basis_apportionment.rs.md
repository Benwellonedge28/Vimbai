# basis_apportionment.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

One cost split over cost centres.

| Rule | Where it is tested |
| --- | --- |
| A centre without a figure takes no cost. A figure that cannot be read is refused, because the other centres would bear its cost | `a_figure_that_cannot_be_read_is_refused_rather_than_moving_its_cost_to_others` |

**Contract:** TRUST8-059 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/basis_apportionment.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Normalize approved weights and eligible target scope; use exact allocation and document rounding residual.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ApportionmentWeightInvalid produces no proposed split. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-059-A1

12 split 1:3 gives 3 and 9 regardless of input order. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Conserve apportioned cost to declared scale

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `fb63f1a0b27fa15d5789731628611e28a5be899f`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Costing allocation owner

**Typed input and preconditions:** AllocationId, exact source cost, eligible basis revision and stable ordering; pinned uses Money allocation at six places and handles zero basis..

**Required result:** Return per-centre exact amounts plus unallocated remainder or explicit zero-basis status, preserving conserved total.

**Failure/no-effect boundary:** Mixed-scope/duplicate centers rejected before allocation; no ledger effect from calculation.

**Acceptance cases (NotRun):**

- B113-18-A: Equal basis among three retests conserved exact total and deterministic order.
- B113-18-B: All-zero basis returns original cost unallocated, never synthetic centre.


## Stable residual allocation on complete measured drivers

### Ownership

This file owns apportionment and exact unallocated residual.

### Does not own

This file does not own recognition, cash or posting.

### Invariants

Legacy missing basis can default zero and order follows inputs. Qualified allocation separates unknown from measured zero, checks full driver set and assigns residual using stable approved recipient order. Zero total leaves entire pool unallocated.

### Integration

~~~text
Qualified pool and drivers
   ↓
Stable residual allocation on complete measured drivers
   ↓
Costing and Accounting review
~~~

### Scalability

Page fixed driver population with exact coverage.

### Determinism

Pin basis, rounding and recipient IDs.

### Resource safety

Reject duplicate IDs or ambiguous basis.

### Errors

DriverMissing, UndefinedBasis, RecipientConflict.

### Serialization

Run IDs, exact driver and allocated/unallocated Money.

### Testing

**Proposed; NotRun.** 100.01 equally gives 33.34/33.34/33.33 under stable IDs; permutation unchanged and zero basis holds full amount.


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the basis apportionment module surface contract for Costing `basis_apportionment`. Planned target `src/basis_apportionment/mod.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 899.

Future planned module rust/crates/domains/costing/src/basis_apportionment/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../COSTING-DESIGN.md) line 899.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Delegated arithmetic conserves input: assigned plus explicit unassigned (including any rounding residual) equals pool amount per currency. A driver is dimension-qualified and nonnegative for proportional allocation. Cycles cannot run unless the selected calculation contract explicitly supports the method. Declare only these mapped child interfaces: `apportionment_basis.rs`, `apportionment_evidence.rs`, `apportionment_execution.rs`, `apportionment_registry.rs`, `apportionment_request.rs`, `apportionment_result.rs`, `apportionment_revision.rs`, `apportionment_rule.rs`, `bases/`, `validation/`. Registration does not execute work. The [current flat Rust module](basis_apportionment.rs) must remain the only root until an atomic layout migration. Implement children under it first; activating `src/basis_apportionment/mod.rs` alongside the flat root is invalid. Preserve all public exports and fixtures during any later move.

Reconciliation rule: The flat basis apportionment source remains active; planned child contracts separate basis descriptors, supplied driver and calculation outputs, without selecting unsupported basis. Exact direct child designs: `apportionment_basis.rs.md`, `apportionment_evidence.rs.md`, `apportionment_execution.rs.md`, `apportionment_registry.rs.md`, `apportionment_request.rs.md`, `apportionment_result.rs.md`, `apportionment_revision.rs.md`, `apportionment_rule.rs.md`, `bases/mod.rs.md`, `validation/mod.rs.md`.

# Integration

```text
scoped pool balances and qualified dated driver observations
   ↓
basis apportionment module surface
   ↓
allocation reconciliation and cost object projections
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate basis apportionment module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`InvalidDriver`, `UndefinedBasis`, `CycleUnsupported`, `ConservationMismatch`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `PoolSnapshotId`, `DriverObservationId`, `RuleRevision`, `Currency`, `InputAmount`, `AssignedAmount`, `ResidualAmount`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Fixture B1 missing driver and B2 observed zero driver remain separately labeled; ten direct contract children, no implicit allocated amount.

Use [E](../COSTING-ACCEPTANCE-149.md#e) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/costing/src/basis_apportionment.rs` to the master-planned future façade `rust/crates/domains/costing/src/basis_apportionment/mod.rs` (master `rust/crates/domains/costing/COSTING-DESIGN.md:899`). The current flat module remains the single active implementation. Current source SHA-256: `e575808ce53924f79e82e5b772e648de221ac8d2ce9dc759c8adb899a33dd037`, predecessor design SHA-256: `436f03a451f9c6dcac51770d305c1ae6d008e9e56acc4dd89be055c4d0414666`. The current owner contract describes: Normalize approved weights and eligible target scope; use exact allocation and document rounding residual.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 8 of 8 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `basis_apportionment.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create_rule` (L63), `rules` (L78), `apportion` (L125), `results` (L191).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
basis_apportionment flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`apportionment_rule.rs.md`](basis_apportionment/apportionment_rule.rs.md) (SHA-256 `1a3b39f04034ebb246a7c54028f4e27dd0b8f9d606b3e031a3b2b65801fb8a72`).
- [`apportionment_basis.rs.md`](basis_apportionment/apportionment_basis.rs.md) (SHA-256 `969dae42e4aef82f7972674c90287ef9d13855699ece7648c04558ae7df1eab1`).
- [`apportionment_request.rs.md`](basis_apportionment/apportionment_request.rs.md) (SHA-256 `56c354861d9f2e6efbd3ebdc34af5e183d1110087e51d9ccdfdbc981bd766888`).
- [`apportionment_result.rs.md`](basis_apportionment/apportionment_result.rs.md) (SHA-256 `234b9e995a1fa8ffed6b4d3693d18bf02584e4f120d25dee45337900c07bf585`).
- [`apportionment_registry.rs.md`](basis_apportionment/apportionment_registry.rs.md) (SHA-256 `8e1ef66879c83e4fc80f9dfeb77798e7441b6aecbb94bd698e0772925a421178`).
- [`apportionment_execution.rs.md`](basis_apportionment/apportionment_execution.rs.md) (SHA-256 `178c6fbd001688510aa474c47e13a6dc7a205f4d4b7e403c901f385d498c7bdb`).
- [`apportionment_revision.rs.md`](basis_apportionment/apportionment_revision.rs.md) (SHA-256 `559c3dd3eb3137563a2f4a4c91d0f7d9658b5dd1375727bffd8f54531c4c3c7e`).
- [`apportionment_evidence.rs.md`](basis_apportionment/apportionment_evidence.rs.md) (SHA-256 `23fa679d89892791f21485f7bd2d8d3a74f991bdc1649fa42923c21e45135844`).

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

**Proposed EXT142-FACADE-5170 (NotRun).** Compare the pinned `create_rule` declaration at source line 63 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `rent_follows_the_floor_area_of_each_centre`, `a_third_of_a_cent_is_not_lost_between_the_parts`, `a_basis_of_zero_leaves_the_cost_unapportioned_rather_than_inventing_a_share`, `a_centre_without_a_figure_for_the_basis_is_named_with_a_zero_share`, `a_rule_states_which_basis_a_cost_follows_and_is_kept_in_the_callers_book`, `results_are_listed_within_the_book_and_narrowed_by_cost_type` No source migration, build, or runtime acceptance was performed.
