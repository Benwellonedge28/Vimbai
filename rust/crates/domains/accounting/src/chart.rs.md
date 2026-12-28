# chart.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The accounts a new Book starts with.

| Rule | Where it is tested |
| --- | --- |
| Every account of the Book is looked at before a standard one is added | Not tested in this file; the reading itself is tested in the database part |
| A business has an account "Cash Rounding Differences" | `cash_that_was_rounded_clears_the_whole_debt_and_the_cent_is_kept_apart` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

**Contract:** TRUST7-038 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/chart.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Resolve stable chart/account identity and exact revision at stated effective date, preserving historical alias meaning.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

ChartAccountRevisionUnavailable prevents latest fallback. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-038-A1

Account display code reused: old report resolves former stable ID or explicitly refuses. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Qualified opening chart receipt

### Ownership

This file owns Versioned standard seeds.

### Does not own

This file does not own Posting balances.

### Invariants

Preserve pre-existing customized account identities; equal account labels do not prove intended seed identity.

### Integration

~~~text
Book kind and exact catalogue revision
   ↓
Qualified opening chart receipt
   ↓
Ledger accounts and UI
~~~

### Scalability

Page qualified account set.

### Determinism

Pin stable chart identities.

### Resource safety

No overwrite of customized accounts.

### Errors

ChartConflict, CoverageIncomplete.

### Serialization

Account IDs and template revision.

### Testing

**Proposed; NotRun.** Same count with mismatched account IDs fails on configured backend.


---

## Candidate 112: planned canonical flat-root migration design

# Ownership

This file owns the proposed Accounting contract for `src/chart/mod.rs`, listed in the [pinned design](../ACCOUNTING-DESIGN.md). Preserve current chart APIs while routing lifecycle, hierarchy, templates and mapping through explicit Book scope.

No implementation file exists at the verified revision.

Future planned module rust/crates/domains/accounting/src/chart/mod.rs represented here in existing flat source companion; no parallel root or runtime migration. [Pinned master](../ACCOUNTING-DESIGN.md) line 547.

# Does not own

This file does not own source-domain facts, exact-money types (Common), arithmetic primitives (Calculations), authoritative posting or receipts (Ledger Core and Ledger Services), transport, tenant permissions or database durability.

# Invariants

Accept the authorized Book scope and a versioned command or query carrying the applicable subset of `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Preserve current chart APIs while routing lifecycle, hierarchy, templates and mapping through explicit Book scope. Exhibit the source cut and policy revision in the result. For journal-producing behavior, return a typed intent or the verified original outcome; projection-only behavior produces no financial mutation. Preserve the flat module and existing routes until parity is demonstrated. At cutover, only one Rust module root implements each path family.

Reconciliation rule: The chart composition facade preserves exact account links, template and mapping revisions while historical and proposed versions remain distinct. Exact direct child designs: `account.rs.md`, `classification.rs.md`, `hierarchy/mod.rs.md`, `lifecycle/mod.rs.md`, `mappings/mod.rs.md`, `normal_balance.rs.md`, `templates/mod.rs.md`, `validation/mod.rs.md`.

# Integration

```text
Authorized Book chart edits and mapped account usage
   ↓
Accounting chart/mod
   ↓
Accounting account resolver or chart read view
```

Bind Book scope, operation or query key and source revision before eligibility checks. Only Ledger Services may supply durable posting confirmation; absence keeps the state unresolved.

# Scalability

No semantic limit is imposed on the number of Books, source records or evidence revisions. Process ordered pages at a fixed cut; if the configured work budget is exhausted return a continuation, never a final partial result.

# Determinism

For `chart/mod`, identical scope, applicable typed inputs, source cut and policy produce identical decisions. Use effective-date order with stable source ID as tie-break where policy permits; unresolved ambiguity is a conflict. Do not use wall-clock or delivery order as policy.

# Resource safety

Use safe Rust. Bound queued work and per-page allocations by configured budgets and make cancellation resumable at the last completed boundary. If interruption follows submission, reconcile the original outcome before retrying.

# Errors

Keep these domain conditions distinguishable: Cycle; historical-use unknown; conflicting code or revision. Reject invalid input and scope mismatch without any side effect. Mark conflicts non-retryable until revision resolution, and preserve the original operation ID on uncertain outcomes.

# Serialization

For persisted own-state and interoperable results use an explicitly versioned schema for the applicable fields `ChartId, AccountId, AccountRevision, EffectiveRange, ScopeKey`. Encode exact amounts using Common representations, preserve unit identity and the distinction between zero, absent and unsupported; never downcast to binary floating point or change legacy wire fields in place.

# Testing

File-specific proposed acceptance (NotRun): Two charts share labels but distinct IDs and mapping editions; direct child list contains each exact local namespace once, preserve prior import names and no account mutation.

Use the [ACC104-07 acceptance case](../ACCOUNTING-CUTOVER-ACCEPTANCE-104.md#acc104-07) for the end-to-end boundary. Add module-level checks for this specific rule: Preserve current chart APIs while routing lifecycle, hierarchy, templates and mapping through explicit Book scope. Include at least one negative case from Errors; compare causal IDs and effects, not only totals. New contract tests are NotRun; existing test results cover the unchanged source only.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/accounting/src/chart.rs` to the master-planned future façade `rust/crates/domains/accounting/src/chart/mod.rs` (master `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:547`). The current flat module remains the single active implementation. Current source SHA-256: `6f5deb61226f45bc10307301abf176df4f93306b8b8f078af225210763ecb475`, predecessor design SHA-256: `bcd6b87da7f0d1b2e7b6e6daa11605e662a9c9612a549f82048f8d37f04df707`. The current owner contract describes: Resolve stable chart/account identity and exact revision at stated effective date, preserving historical alias meaning.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 8 of 8 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `chart.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `StandardAccount` (L25), `CORE` (L72), `BUSINESS` (L87), `PERSONAL` (L214), `HOUSEHOLD` (L222), `GROUP` (L230), `NONPROFIT` (L238), `opening_chart` (L255), `opening_numbers` (L272), `seed_opening_chart` (L284).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
chart flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`account.rs.md`](chart/account.rs.md) (SHA-256 `9f2555582e156386acbf5dcbfd7c1c007d3cb85cebbcbda45257d17304c7670d`).
- [`classification.rs.md`](chart/classification.rs.md) (SHA-256 `7ce477f8bc24c09c4d6afe02acb6989f0e069fbdefecb9080ebf521785af4900`).
- [`normal_balance.rs.md`](chart/normal_balance.rs.md) (SHA-256 `69ce0fc39b736c1c0beff7da946f5497243d240f3fbede37de737e688b1094d5`).
- [`mod.rs.md`](chart/hierarchy/mod.rs.md) (SHA-256 `929b008152fa1546e4bac141fef7aac7b1989f2596a7951270a2d45f1b7247a3`).
- [`mod.rs.md`](chart/lifecycle/mod.rs.md) (SHA-256 `da6f0a5e40d8825b5e769c45d9bb1d2019c6acd7058695aa77874f484a657a48`).
- [`mod.rs.md`](chart/mappings/mod.rs.md) (SHA-256 `ae1a831fcc84e4b6071f484d3cbcb21c93cd74edeeeb6c24cd671c77cbbea14e`).
- [`mod.rs.md`](chart/templates/mod.rs.md) (SHA-256 `a8364b8976d71274c073131664b071d3ee50741bccef90bc03b9180207fa39c8`).
- [`mod.rs.md`](chart/validation/mod.rs.md) (SHA-256 `6478effa9fae3959fce543d16b126285685db7f0d3b14bc404ef6bcac829707c`).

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

**Proposed EXT142-FACADE-4277 (NotRun).** Compare the pinned `StandardAccount` declaration at source line 25 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `every_tier_opens_with_the_accounts_every_set_of_books_has`, `a_tier_gets_its_own_accounts_and_no_others`, `a_chart_is_in_number_order_and_never_repeats_a_number`, `an_unknown_tier_still_opens_with_the_core_chart`, `seeding_a_book_writes_the_chart_and_running_it_again_adds_nothing`, `a_chart_somebody_has_edited_keeps_their_work`, `a_new_book_can_be_written_in_without_being_configured_first`, `a_book_that_renames_its_sales_account_still_sells_through_it`, `a_book_opened_before_roles_existed_still_answers_by_name`, `a_purpose_belongs_to_one_account_and_cannot_be_claimed_twice` No source migration, build, or runtime acceptance was performed.
