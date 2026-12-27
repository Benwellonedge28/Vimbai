# profit_loss.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

From what was sold to what is left.

| Rule | Where it is tested |
| --- | --- |
| Each step down to the profit after tax | `step_by_step_to_what_is_left` |
| Other income is part of the profit, and not of the margins on sales. It was left out of the profit until 2026-12-27 | `other_income_is_profit_and_no_part_of_the_gross_margin` |
| A loss is not taxed | `a_loss_is_not_taxed_and_needs_no_rate` |
| A tax rate nobody sent is named; it was a quarter | `a_rate_nobody_sent_is_named_and_not_guessed` |
| Without sales there is no margin | `without_sales_there_is_no_margin` |
| A change is of the size of what was there before, and there is none from nothing | `coming_out_of_a_loss_is_a_rise` |
| Every digit is kept | `a_long_amount_keeps_every_digit` |
| A figure that cannot be read is refused | `a_figure_that_cannot_be_read_is_refused` |

**Contract:** TRUST8-054 · **Owner lane:** Budgeting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/profit_loss.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Model exact forecast income and costs at aligned scope without labelling outcomes actual.

## Boundary and compatibility

Budgeting owns plan and forecast revisions, not actual results or ledger posting. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BudgetPeriodBasisMismatch precludes comparability. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-054-A1

Modeled 100 less 30 gives 70 and no ledger change. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Projected profit baseline comparison

### Ownership

This file owns Projected profit baseline comparison as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Legacy net income comparison uses absolute prior income and emits display zero for a zero denominator; qualified projection preserves signed exact difference, typed missing and undefined denominator separately.

### Integration

~~~text
Budgeting owner evidence
   ↓
Projected profit baseline comparison
   ↓
Projected profit baseline comparison consumer with a pinned Book scope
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

**Proposed; NotRun.** Prior −USD50, current USD10 yields +USD60 and +120% on an absolute denominator. Prior exact zero yields +USD10 and undefined percentage, while missing prior gives unresolved comparison.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the profit loss module surface contract for Budgeting `profit_loss`. The planned target `src/profit_loss/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 869.

The future planned module rust/crates/domains/budgeting/src/profit_loss/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 869.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Projected statements stay distinct from financial actuals. Consolidation and funding references do not create new source transactions. Separate operating vs cash timing and disallow combining currencies without an independently qualified dated rate. Expose declared child interfaces: `budgeted_profit_loss.rs`, `cost_of_sales_projection.rs`, `depreciation_reference.rs`, `financing_cost_reference.rs`, `gross_profit_projection.rs`, `legacy_profit_loss_adapter.rs`, `margin_projection.rs`, `net_profit_projection.rs`, `operating_expense_projection.rs`, `operating_profit_projection.rs`, `profit_loss_comparison.rs`, `projected_profit_loss.rs`, `revenue_projection.rs`, `tax_projection_reference.rs`. Importing them does not authorize a mutation. Keep the [existing flat module](profit_loss.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The planned facade preserves supplied profit/loss projection reference, exact source cut and forecast versus observed classification separately; it does not calculate recognition or post. Existing flat source remains authoritative until compatibility-tested migration. Direct child designs (not source): [budgeted_profit_loss.rs.md](profit_loss/budgeted_profit_loss.rs.md), [cost_of_sales_projection.rs.md](profit_loss/cost_of_sales_projection.rs.md), [depreciation_reference.rs.md](profit_loss/depreciation_reference.rs.md), [financing_cost_reference.rs.md](profit_loss/financing_cost_reference.rs.md), [gross_profit_projection.rs.md](profit_loss/gross_profit_projection.rs.md), [legacy_profit_loss_adapter.rs.md](profit_loss/legacy_profit_loss_adapter.rs.md), [margin_projection.rs.md](profit_loss/margin_projection.rs.md), [net_profit_projection.rs.md](profit_loss/net_profit_projection.rs.md), [operating_expense_projection.rs.md](profit_loss/operating_expense_projection.rs.md), [operating_profit_projection.rs.md](profit_loss/operating_profit_projection.rs.md), [profit_loss_comparison.rs.md](profit_loss/profit_loss_comparison.rs.md), [projected_profit_loss.rs.md](profit_loss/projected_profit_loss.rs.md), [revenue_projection.rs.md](profit_loss/revenue_projection.rs.md), [tax_projection_reference.rs.md](profit_loss/tax_projection_reference.rs.md).

# Integration

```text
qualified component plans and explicit FX/period assumptions
   ↓
profit loss module surface
   ↓
projected statements and management review
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible profit loss module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `ComponentMissing`, `QuoteUnavailable`, `ProjectionCycle`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `BudgetComponentId`, `Edition`, `Period`, `Scope`, `OriginalCurrency`, `QuoteRef`, `Amount`, `ProjectionStatus`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy budget report links projection R1 and observed result R2 from distinct source cuts. Verify both references and labels separately in present and future facade fixture, no conversion of projection into ledger-backed actual, no runtime mutation.


Apply [F](../BUDGETING-ACCEPTANCE-154.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/budgeting/src/profit_loss.rs` to the master-planned future façade `rust/crates/domains/budgeting/src/profit_loss/mod.rs` (master `rust/crates/domains/budgeting/BUDGETING-DESIGN.md:869`). The current flat module remains the single active implementation. Current source SHA-256: `919b60895945d9d74dbc1f6edec2d85e995aac160f13866c09971561a93aa5e8`, predecessor design SHA-256: `3978d5f63164e9ea7491781d519fda06a2fd4eadc165887650ae9cf9ab0b0b8a`. The current owner contract describes: Model exact forecast income and costs at aligned scope without labelling outcomes actual.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 14 of 14 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `profit_loss.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `PnLInput` (L25), `PnLStatement` (L59), `prepare_pnl` (L94), `PnLComparison` (L141), `compare_pnl` (L153), `profit_loss_prepare_from_json` (L204), `profit_loss_compare_from_json` (L213).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
profit_loss flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`budgeted_profit_loss.rs.md`](profit_loss/budgeted_profit_loss.rs.md) (SHA-256 `08721ce137c3510c61e07ddffeba1fdf0a35539513171b914f8c9e69912e61fb`).
- [`projected_profit_loss.rs.md`](profit_loss/projected_profit_loss.rs.md) (SHA-256 `95a20d481ed451e72aef0362b31b855c6cc140b9520fce7421bb8d0fed2a812b`).
- [`revenue_projection.rs.md`](profit_loss/revenue_projection.rs.md) (SHA-256 `52f74eb391bdfab466066e36de82b8f03688a89cd89591c56cec1d13b3cdffe2`).
- [`cost_of_sales_projection.rs.md`](profit_loss/cost_of_sales_projection.rs.md) (SHA-256 `484678d32641b6d88732882249015cd98d06e68b3375cb685e8128f5b1a8c30c`).
- [`gross_profit_projection.rs.md`](profit_loss/gross_profit_projection.rs.md) (SHA-256 `de28307e91c30652b767f37782fe251abdc669bb704d5c5b0dfa87a06c0dfdd1`).
- [`operating_expense_projection.rs.md`](profit_loss/operating_expense_projection.rs.md) (SHA-256 `1317e19c12b0d21736d9572d1f2c56f4ee819defb2725bc1cddd6b594f50d3bf`).
- [`operating_profit_projection.rs.md`](profit_loss/operating_profit_projection.rs.md) (SHA-256 `28bbfc9bf4393615491c49a124a13ef402415a5e9aa4fb47a60e8c4913c201bc`).
- [`depreciation_reference.rs.md`](profit_loss/depreciation_reference.rs.md) (SHA-256 `97386376ce76690e1ce7756a734227ac5ec0cf5d2d4227d449c76f14993ab14e`).
- [`financing_cost_reference.rs.md`](profit_loss/financing_cost_reference.rs.md) (SHA-256 `c824d714a322837c7bf0f5fab580321a7b638628393deaeba36e59f24b86d241`).
- [`tax_projection_reference.rs.md`](profit_loss/tax_projection_reference.rs.md) (SHA-256 `edd6a1a061524020fe6e41d7055b7aceddbfb657d53f60653680fc37400d51c9`).
- [`net_profit_projection.rs.md`](profit_loss/net_profit_projection.rs.md) (SHA-256 `1d447aaeae721109449256686ca488659633f22e631f8af2f6e7cf0cf98f5904`).
- [`margin_projection.rs.md`](profit_loss/margin_projection.rs.md) (SHA-256 `c55480b1bf58aadd9a82226cbfcce180f83931cd020a451365c4f12b69b1ea0f`).
- [`profit_loss_comparison.rs.md`](profit_loss/profit_loss_comparison.rs.md) (SHA-256 `fe177c53e27b3daf42e070dc506505aa175231a576f59354e2549139608b1814`).
- [`legacy_profit_loss_adapter.rs.md`](profit_loss/legacy_profit_loss_adapter.rs.md) (SHA-256 `29e824732f72cf9707c79add3f2639405087d05a78609a79d18ea7cd0a5e8d6d`).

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

**Proposed EXT142-FACADE-4758 (NotRun).** Compare the pinned `PnLInput` declaration at source line 25 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `statement_ladder`, `margins_ignore_other_income`, `a_loss_is_not_taxed`, `zero_revenue_guards_all_margins`, `compare_uses_absolute_prior_income`, `a_revenue_past_double_precision_keeps_every_digit`, `the_doors_read_the_published_shape` No source migration, build, or runtime acceptance was performed.
