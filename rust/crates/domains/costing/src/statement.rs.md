# statement.rs design contract

**Contract:** TRUST8-066 · **Owner lane:** Costing · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/costing/src/statement.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Generate scoped reproducible statement with exact ordered lineage and explicit coverage.

## Boundary and compatibility

Costing owns cost interpretation, not asset record, inventory and durable financial effect authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CostStatementIncomplete withholds certified total if mandatory pool unavailable. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-066-A1

Direct 7 and overhead 3 yield 10; unknown overhead does not become 0. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 113 readiness rider: Publish cost statement on immutable qualified source cuts

[Review scope](../../../../../review/BATCH-113-SALE-STOCK-RECEIVABLES-PACKET.md). Existing design and scoped repository observations reconciled in this sale, stock and receivables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `194a60b49ed279773a6a4488c20585f3d237ca3e`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Costing derives, Reporting/Accounting approve

**Typed input and preconditions:** StatementId, opening/closing stock cuts, eligible purchases/carriage, exact units and source revisions; pinned derives COGS and can append expense rows..

**Required result:** Preserve compatibility but bind a protected statement revision and total to named validated inputs; duplicate expense operation resolves original evidence.

**Failure/no-effect boundary:** Do not silently revise previous cost statement or infer COGS from unqualified closing quantity.

**Acceptance cases (NotRun):**

- B113-23-A: Eligible stocks and purchases reproduce exact gross profit with independent receipts.
- B113-23-B: Identical figure derived from unavailable closing count cannot qualify publication.


## Reconciled implementation contract: Production cost denominator coverage

### Ownership

This file owns Production cost denominator coverage as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Legacy production-cost statement returns a nil per-unit value when nothing is produced. Keep the legacy representation, but distinguish KnownZeroUnits from missing production evidence and retain WIP and accepted unit identity separately.

### Integration

~~~text
Costing owner evidence
   ↓
Production cost denominator coverage
   ↓
Production cost denominator coverage consumer with a pinned Book scope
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

**Proposed; NotRun.** For USD20 qualified manufacturing costs and zero accepted units show undefined per-unit plus the USD20 cost; when the accepted-unit source is missing, the denominator remains unknown rather than verified zero.


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the statement module surface contract for Costing `statement`. Planned target `src/statement/mod.rs` appears in the [pinned master](../COSTING-DESIGN.md) at source line 2284.

Future planned module rust/crates/domains/costing/src/statement/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../COSTING-DESIGN.md) line 2284.

# Does not own

This file does not own Common Money, the pure Cost Accounting formulas, Inventory movement authority, Accounting recognition, Ledger posting, settlement or Book/tenant grants.

# Invariants

Report and control observations are derived snapshots. Separate provisional, missing, verified zero and final results. Report generation, delivery, reconciliation and accounting effect are independent states. Declare only these mapped child interfaces: `accounting/`, `cost_statement.rs`, `cost_statement_line.rs`, `cost_statement_request.rs`, `cost_statement_section.rs`, `cost_statement_snapshot.rs`, `lifecycle/`, `management/`. Registration does not execute work. The [current flat Rust module](statement.rs) must remain the only root until an atomic layout migration. Implement children under it first; activating `src/statement/mod.rs` alongside the flat root is invalid. Preserve all public exports and fixtures during any later move.

Reconciliation rule: The flat costing statement source remains active; planned facade references exact source records, statement edition and supplied result independently of Ledger posting. Exact direct child designs: `accounting/mod.rs.md`, `cost_statement.rs.md`, `cost_statement_line.rs.md`, `cost_statement_request.rs.md`, `cost_statement_section.rs.md`, `cost_statement_snapshot.rs.md`, `lifecycle/mod.rs.md`, `management/mod.rs.md`.

# Integration

```text
pinned qualified cost and evidence snapshots
   ↓
statement module surface
   ↓
report readers and control owners
```

Resolve existing owner evidence without guessing and record typed result/provenance before exposing output.

# Scalability

No semantic limit is imposed on legitimate statement module surface inputs. Use admitted bounded work, deterministic continuations for large scopes, and explicit incomplete status when progress stops.

# Determinism

Pin tenant, Book, currency, method and source revisions before execution. Order equal candidates by stable scoped IDs; use an explicit, invariant-preserving tie rule for residuals rather than iteration order.

# Resource safety

Use safe Rust, checked exact arithmetic via owners, operational budgets and redacted evidence. Release write guards before remote lookups; cooperative cancellation must not discard committed effects.

# Errors

`IncompleteSnapshot`, `ScopeMismatch`, `UnverifiedResult`, `BudgetExceeded` are typed where applicable. Never convert missing source, ambiguity, unknown commit or a resource ceiling into a verified zero or success.

# Serialization

Version `SnapshotId`, `Watermark`, `Currency`, `Basis`, `KnownAmount`, `MissingCount`, `Completeness`. Carry exact Money as an accepted lossless format and preserve explicit currency, measurements and nullable status. Distinguish absent, unknown, invalid and measured zero.

# Testing

File-specific proposed acceptance (NotRun): Fixture St1 generated with one unresolved line; eight direct contracts retain unresolved line and prior statement edition, no posting inferred.

Use [T](../COSTING-ACCEPTANCE-149.md#t) and the invariant above. Assert the exact source identity and result and verify no unintended business writes; **NotRun** for this planned module.
