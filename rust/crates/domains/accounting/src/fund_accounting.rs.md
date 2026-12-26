# fund_accounting.rs design contract

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Funds held for a purpose.

| Rule | Where it is tested |
| --- | --- |
| The totals add up every fund | Not tested in this file; the reading itself is tested in the database part |

**Batch 065 implementation handoff reconciliation.** Existing fund records and transfers retain their legacy semantics; the proposed restricted-capacity calculation requires independent basis and authority. See [operation contracts](../../../../../review/BATCH-065-OPERATION-INDEX.md) and [acceptance method](../../../../../review/BATCH-065-ACCEPTANCE-METHOD.md). Existing master requirements remain intact. No runtime verification performed.

**Contract:** TRUST7-046 · **Owner lane:** Accounting · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/accounting/src/fund_accounting.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind fund, restriction, exact amount and source evidence; distinguish transfers from newly recognized resources.

## Boundary and compatibility

Accounting owns interpretation and posting proposals. Reuse Common Money and Calculations contracts; no duplicate posting authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

FundRestrictionViolation refuses reclassification. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-046-A1

Restricted to unrestricted transfer requires independent release approval. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Fund projection does not create spendable funds

### Ownership

This file owns Exact restricted-fund presentation.

### Does not own

This file does not own Holding, transferring or assigning funds.

### Invariants

Compute admitted scope only. Unassigned amount is a distinct projection and restriction remains separate from balance.

### Integration

~~~text
Fund transactions plus approved coverage
   ↓
Fund projection does not create spendable funds
   ↓
Fund reports
~~~

### Scalability

Page source transactions by fund and cut.

### Determinism

Pin attribution and status filters.

### Resource safety

No virtual income for missing evidence.

### Errors

UnassignedFunding, CoverageIncomplete.

### Serialization

Source and exact totals with restriction references.

### Testing

**Proposed; NotRun.** Of USD100, USD80 evidenced and USD20 unassigned; never publish USD20 as applied.


## Candidate 121: future owner-local module boundary (design-only; NotRun)

The live flat source `src/fund_accounting.rs` and its companion remain the sole active module. This preserves the proposed nested contract as an explicit future split, never an additional current module or runtime migration. Exact master path `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md` line 1320; direct owner-local child documentation verified: fund.rs, restricted_funds.rs, unrestricted_funds.rs, endowments.rs, grants/mod.rs, interfund_transactions.rs, fund_balances.rs, reporting.rs. The migration is blocked until source, consumers and acceptance pass independently.

Fund accounting root separates fund classification, sourced grant records, restrictions and independent receipt evidence; records do not authorize movement.

Proposed acceptance (NotRun): Two synthetic grant records carry equal amounts but one is pledged and one links receipt, and fund IDs differ; reader shows separate markers without release or ledger action.

Named existing case: `ACC103-07` (NotRun).

### Ownership

This file owns the `fund_accounting/mod` Accounting contract for the fund and public accounting reader. Planned source: `rust/crates/domains/accounting/src/fund_accounting/mod.rs`, listed in the [pinned Accounting design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/domains/accounting/ACCOUNTING-DESIGN.md). This source is not implemented at the pinned commit.

### Does not own

This file does not own issuance of permissions, identity, legal advice, provider durability, financial recognition, transport delivery or cryptographic primitives. It uses the owning ports and reports observed results without recreating those authorities.

### Invariants

Expose restricted fund accounting under owner facts, not fund custody or transfers.

Group qualification: Restricted, approved, received and posted need distinct proof.

### Integration

```text
fund owner restrictions and observed movements
   ↓
rust/crates/domains/accounting/src/fund_accounting/mod.rs
   ↓
fund and public accounting reader
```

Logical roles: FundId, RestrictionEdition, ExactPosition, DurableEffect. These are contract roles, not existing signatures or data types at this pin.

### Scalability

No semantic limit is imposed on eligible scoped `fund_accounting` records. Use named limits on input, fan-out or in-flight work and return actual observed coverage, not a silently truncated result.

### Determinism

Pin immutable versions, authorized selection, locale or rendering profile when applicable, and a stable key order. Replay from the same allowed inputs must preserve typed results and safely report changed authority.

### Resource safety

Use Safe Rust and bounded processing with explicit cancellation. Release scoped temporary buffers, cursors, staged resources and permits after every outcome. Do not treat disposal of transient work as confirmed rollback of any durable owner side effect.

### Errors

Distinguish unavailable required evidence, invalid or unsupported input, scope mismatch and incomplete coverage. For this module, a failed condition in its invariant prevents qualification; if an owner change is uncertain, reconcile the original operation rather than infer rollback.

### Serialization

Carry FundId, RestrictionEdition, ExactPosition, DurableEffect with schema version, scoped stable references and actual evidence grade. Use only authorized fields. Preserve missing, redacted or unsupported values separately from explicit zero/null.

### Testing

[ACC103-07 acceptance](../ACCOUNTING-DESIGN.md) (NotRun). Cover this file’s exact invariant with qualifying and failing fixtures, checking typed result, scope/edition, and any actual owner outcome rather than a display status.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/accounting/src/fund_accounting.rs` to the master-planned future façade `rust/crates/domains/accounting/src/fund_accounting/mod.rs` (master `rust/crates/domains/accounting/ACCOUNTING-DESIGN.md:1320`). The current flat module remains the single active implementation. Current source SHA-256: `f3ca7886c4c74134b324d94c3be9c42154c4c9c1b9cc3eb87302c2a670682087`, predecessor design SHA-256: `e03951c20a33aa52553c61234675c6f64bd1aa13cc611d318eac891a38ef9a44`. The current owner contract describes: Bind fund, restriction, exact amount and source evidence; distinguish transfers from newly recognized resources.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 8 of 8 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `fund_accounting.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `net_assets` (L27), `totals` (L32), `create_fund` (L51), `list_funds` (L81), `record_transaction` (L106), `list_transactions` (L157).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
fund_accounting flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`fund.rs.md`](fund_accounting/fund.rs.md) (SHA-256 `a22671719a76ebaa0d4ad727c1abb29d0634677a156eb486e03891902569c8fe`).
- [`restricted_funds.rs.md`](fund_accounting/restricted_funds.rs.md) (SHA-256 `b53d805a8f36ee3d622ee5ce3d8f8ec7a40a172ca9eabe3363779c2ab3097698`).
- [`unrestricted_funds.rs.md`](fund_accounting/unrestricted_funds.rs.md) (SHA-256 `d03a0c80cb0a6a4087691c12421347630b174a59c3463bad1aad53a97aeddfeb`).
- [`endowments.rs.md`](fund_accounting/endowments.rs.md) (SHA-256 `e849748f17be32db69de7aca51d27802151f178b609a8dbc3414fafb988b8357`).
- [`mod.rs.md`](fund_accounting/grants/mod.rs.md) (SHA-256 `88e6630437bca9065e7e5752094ec2935ca93959b78b79c758ec108287099796`).
- [`interfund_transactions.rs.md`](fund_accounting/interfund_transactions.rs.md) (SHA-256 `3f6a0011865d1d24cfac235d3e18878540446eba6fa6b0ce44ad75923c58a58f`).
- [`fund_balances.rs.md`](fund_accounting/fund_balances.rs.md) (SHA-256 `f8142bf2724bc29ca2998f6db7c649268de60c42eab9f3b266620fbdfa8c5e9e`).
- [`reporting.rs.md`](fund_accounting/reporting.rs.md) (SHA-256 `4aa34f9957d1b65f461de81eb875af168f5d2f35453c6487cc35eb6401c140ed`).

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

**Proposed EXT142-FACADE-4302 (NotRun).** Compare the pinned `net_assets` declaration at source line 27 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `net_assets_are_the_balance_plus_income_less_expenses`, `totals_split_the_transactions_by_direction`, `a_fund_is_created_with_its_net_assets_derived`, `a_transaction_leaves_the_balance_alone_and_rederives_the_rest`, `a_movement_past_double_size_keeps_every_digit`, `a_transaction_against_an_unknown_fund_is_refused`, `a_company_totals_its_funds_separately` No source migration, build, or runtime acceptance was performed.
