# basis_apportionment.rs design contract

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
