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
