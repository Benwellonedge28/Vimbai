# statement.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Cost statements.

| Rule | Where it is tested |
| --- | --- |
| A gross profit that cannot be read stops the net profit | Not tested in this file; `amount_on` itself is tested in the database part |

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


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/costing/src/statement.rs` to the master-planned future façade `rust/crates/domains/costing/src/statement/mod.rs` (master `rust/crates/domains/costing/COSTING-DESIGN.md:2284`). The current flat module remains the single active implementation. Current source SHA-256: `20f58af45e4f1ac4df5fa88a8844ba1595d792831aacf999c066fdf97af0fed3`, predecessor design SHA-256: `24c607d5d8016018adaedcebb4ada449b2b9cc5d83bce1e96eaa3aa5c96d1eba`. The current owner contract describes: Generate scoped reproducible statement with exact ordered lineage and explicit coverage.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 5 of 5 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `statement.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `generate_trading_statement` (L59), `add_statement_expenses` (L131), `generate_production_statement` (L196), `list_trading_statements` (L263), `list_production_statements` (L278), `get_trading_statement` (L295).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
statement flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`cost_statement.rs.md`](statement/cost_statement.rs.md) (SHA-256 `3964567edbb3d7e20544cd0fa0e66e865439fa1f6dba36ba6a4a17369efe3330`).
- [`cost_statement_request.rs.md`](statement/cost_statement_request.rs.md) (SHA-256 `4c0e42c0ed13f7b67a61b3ff2ac8e1db75a26306839448d5b6a7fe1b273703f4`).
- [`cost_statement_snapshot.rs.md`](statement/cost_statement_snapshot.rs.md) (SHA-256 `5a67fa91370eb15bc732b41232324e95d683f179dfe32ceb0fb581f4be150f09`).
- [`cost_statement_line.rs.md`](statement/cost_statement_line.rs.md) (SHA-256 `8999ed472e9a5f8bb811f37bca49d1989c62d8ed9c0f4b7d71e573c7ca642787`).
- [`cost_statement_section.rs.md`](statement/cost_statement_section.rs.md) (SHA-256 `8f44b0462e5adee5cee9d69e12cf3f36add4b6c6408263ab4f6c8adb9b13c0cb`).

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

**Proposed EXT142-FACADE-5310 (NotRun).** Compare the pinned `generate_trading_statement` declaration at source line 59 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_trading_account_runs_from_sales_to_gross_profit`, `a_closing_stock_bigger_than_the_purchases_carries_the_gross_profit_up`, `adding_expenses_completes_the_statement_and_appends_the_profit_section`, `adding_expenses_to_a_statement_the_caller_does_not_hold_is_a_miss`, `a_production_cost_statement_walks_from_materials_to_the_cost_of_each_unit`, `nothing_produced_leaves_the_cost_per_unit_at_nil_rather_than_dividing`, `both_listings_report_their_rows_under_statements` No source migration, build, or runtime acceptance was performed.
