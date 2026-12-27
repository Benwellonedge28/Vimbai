# budget_register.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A spending plan, kept by the engine for everybody who shares the Book.

| Rule | Where it is tested |
| --- | --- |
| A plan that names no currency is in the Book's own | `a_plan_is_compared_in_the_money_the_book_keeps_now` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| Plan and spending are compared in the money the Book keeps now; the answer names both (`currency`, `planned_in`) | `a_plan_is_compared_in_the_money_the_book_keeps_now` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| A plan in a money the Book never kept is refused by name, and not compared one for one | `a_plan_is_compared_in_the_money_the_book_keeps_now` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| Until 2026-12-27 a plan sent without a currency was written down as dollars. In a Book that never kept dollars it is read as the Book's first money | No test yet |

**Contract:** TRUST7-064 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/budget_register.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Maintain scoped revisioned plan identity and exact approvals, not live balance ownership.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetRevisionConflict retains prior state. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-064-A1

One of two competing amendments wins at same predecessor. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Budget variance preserves department lines and explicit zero

### Ownership

This file owns dimensional budget line identity and variance.

### Does not own

This file does not own recognizing actuals or editing Accounting reports.

### Invariants

Legacy map keys actuals by account and missing can become zero. Qualified lines separate stable department, account, Book, currency, period and edition. Actual counts once under qualified allocation; measured zero and unknown actual are distinct.

### Integration

~~~text
Approved budget and measured actual snapshot
   ↓
Budget variance preserves department lines and explicit zero
   ↓
Variance review
~~~

### Scalability

Page complete evidence without account-only dedupe.

### Determinism

Pin original line/department and actual cut.

### Resource safety

Use exact Money, never fill protected absent actual.

### Errors

CoverageUnknown, DimensionMismatch, DuplicateAllocation.

### Serialization

Plan/line/account/department IDs plus amount and qualification.

### Testing

**Proposed; NotRun.** Two departments share account 4000, keep distinct actual and explicit zero plan after update.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the budget register module surface contract for Budgeting `budget_register`. The planned target `src/budget_register/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 420.

The future planned module rust/crates/domains/budgeting/src/budget_register/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 420.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Line identity uses stable qualified dimensions, not account label alone. Draft, approved and operative versions are distinct. Exact zero is a permissible planned value and differs from absent or invalid; publish no version before scope and required approvals qualify. Expose declared child interfaces: `budget_archive.rs`, `budget_hierarchy.rs`, `budget_index.rs`, `budget_listing.rs`, `budget_lookup.rs`, `budget_query.rs`, `budget_register.rs`, `budget_registration.rs`, `budget_relationship.rs`, `budget_search.rs`, `register_validation.rs`. Importing them does not authorize a mutation. Keep the [existing flat module](budget_register.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Separate registry record identity, source edition and superseded revision history from any approved operational budget. Existing flat implementation and public import paths remain authoritative until reviewed compatibility proof supports an atomic source move. Direct child designs (not source): [budget_archive.rs.md](budget_register/budget_archive.rs.md), [budget_hierarchy.rs.md](budget_register/budget_hierarchy.rs.md), [budget_index.rs.md](budget_register/budget_index.rs.md), [budget_listing.rs.md](budget_register/budget_listing.rs.md), [budget_lookup.rs.md](budget_register/budget_lookup.rs.md), [budget_query.rs.md](budget_register/budget_query.rs.md), [budget_register.rs.md](budget_register/budget_register.rs.md), [budget_registration.rs.md](budget_register/budget_registration.rs.md), [budget_relationship.rs.md](budget_register/budget_relationship.rs.md), [budget_search.rs.md](budget_register/budget_search.rs.md), [register_validation.rs.md](budget_register/register_validation.rs.md).

# Integration

```text
qualified planning requests and approved fiscal/Book references
   ↓
budget register module surface
   ↓
versioned budget definitions and readers
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible budget register module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `InvalidScope`, `ApprovalMissing`, `VersionConflict`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetId`, `LineId`, `Scope`, `Edition`, `Currency`, `Period`, `DimensionKeys`, `ApprovalRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Register toy budget B1 revision 2 and B1 revision 3 with shared title; read both historical editions distinctly, compare existing and future facade result metadata, no activation/approval or financial mutation.


Apply [A](../BUDGETING-ACCEPTANCE-154.md#a) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/budgeting/src/budget_register.rs` to the master-planned future façade `rust/crates/domains/budgeting/src/budget_register/mod.rs` (master `rust/crates/domains/budgeting/BUDGETING-DESIGN.md:420`). The current flat module remains the single active implementation. Current source SHA-256: `aea34f41cd6f3808c237d5639882ae1de2a209eb264db2018a1eed9f9c76f1bc`, predecessor design SHA-256: `cdcfa67864f7792e5a3e0676e48e0e9bce1824c9083f89e489cb1102345d71e8`. The current owner contract describes: Maintain scoped revisioned plan identity and exact approvals, not live balance ownership.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 11 of 11 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `budget_register.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `Line` (L35), `create` (L187), `list_budgets` (L198), `get_budget` (L208), `remove_budget` (L217), `variance` (L256).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
budget_register flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`budget_register.rs.md`](budget_register/budget_register.rs.md) (SHA-256 `5cd185ef0a6a723d22ac51406189086b96341cd08b9c813bc6db01751c79b00e`).
- [`budget_registration.rs.md`](budget_register/budget_registration.rs.md) (SHA-256 `515abdbbfb44a05b77dc3f356a50f0987556979290eabc626b0cab61569dd667`).
- [`budget_lookup.rs.md`](budget_register/budget_lookup.rs.md) (SHA-256 `5df97d7ea8e69e81b29a3cde7d26265d2499d509c99081c2623467f4a3cee472`).
- [`budget_index.rs.md`](budget_register/budget_index.rs.md) (SHA-256 `89cfbaaae617f3d9b609958ddc2391d7207a4e25fc53e5859118e3ba69f6c103`).
- [`budget_query.rs.md`](budget_register/budget_query.rs.md) (SHA-256 `3374d0391a715d6eb8c86b48b085671f1b28583b9166beeae4df7fef78313ed9`).
- [`budget_listing.rs.md`](budget_register/budget_listing.rs.md) (SHA-256 `fd603451a4c0a0e438429eea3f514a04fbb761758c65b9a6426787c64ff1fe23`).
- [`budget_search.rs.md`](budget_register/budget_search.rs.md) (SHA-256 `34e887557b5d594ae04f174ed9dcbedf7a186a172f2c31cd394320fdfbcca3d1`).
- [`budget_relationship.rs.md`](budget_register/budget_relationship.rs.md) (SHA-256 `100645415f827b2f5e5e594249a5c0bac0584e7071f1e39617a2c47c393a7681`).
- [`budget_hierarchy.rs.md`](budget_register/budget_hierarchy.rs.md) (SHA-256 `5e5b31a4f0c8217a9dba73e2e2549ac0e1b295474ac182039f9832571a069ea9`).
- [`budget_archive.rs.md`](budget_register/budget_archive.rs.md) (SHA-256 `1d38075ccb348fb54511ffba6cb3a31bf285f8af51528057fcba4acfc87ed908`).
- [`register_validation.rs.md`](budget_register/register_validation.rs.md) (SHA-256 `de5bf4f72a438503b6d78d29448d84eb537b89ae7a62089abbd44f724dc5c0e9`).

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

**Proposed EXT142-FACADE-4676 (NotRun).** Compare the pinned `Line` declaration at source line 35 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_plan_is_kept_with_its_lines_and_total`, `a_plan_with_no_lines_is_refused`, `a_line_of_nothing_is_refused`, `two_lines_for_one_account_are_refused_and_the_account_is_named`, `a_plan_cannot_end_before_it_starts`, `an_amount_past_double_precision_keeps_every_digit`, `a_plan_is_read_back_by_id_and_listed_newest_first`, `a_removed_plan_is_gone_from_the_list`, `the_variance_says_what_is_left_and_which_accounts_are_past_it`, `a_plan_nothing_has_been_spent_against_says_within`, `spending_exactly_the_plan_is_on_it_rather_than_under_or_over` No source migration, build, or runtime acceptance was performed.
