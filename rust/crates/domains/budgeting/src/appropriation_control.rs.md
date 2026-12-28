# appropriation_control.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

What a department may spend, what it has committed and what it has spent.

| Rule | Where it is tested |
| --- | --- |
| What is left is what was approved, less what is committed, less what is spent | `spending_past_the_commitment_shows_in_what_is_left` |
| Spending more than was committed takes the rest out of what is left. Until 2026-12-27 the commitment went below nothing, so the overspending did not show | `spending_past_the_commitment_shows_in_what_is_left` |
| More cannot be released than is committed, and more cannot come back than was spent | `spending_past_the_commitment_shows_in_what_is_left` |
| Amounts follow a change of the Book's money | `petty_cash_and_appropriations_carry_on_in_the_new_money` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |

**Contract:** TRUST7-063 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/budgeting/src/appropriation_control.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Check exact available scope and qualified budget cut before returning advisory or authorized decision evidence.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

AppropriationLimitExceeded has no effects. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-063-A1

Request one minor unit over available and observe no accepted change. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Spend consumes only its eligible reservation

### Ownership

This file owns conditional appropriation reservation and qualified spend projection.

### Does not own

This file does not own funds movement, Accounting recognition, or universal policy approval.

### Invariants

Legacy transact can drive committed below zero and stores its compatibility behavior. Qualified amount consumption names the exact reservation and current appropriation edition, rejects over-consumption, preserves approved less committed less spent, and uses original effect identity so concurrent reserved capacity is never counted twice.

### Integration

~~~text
Approved appropriation and scoped reservation/spend evidence
   ↓
Spend consumes only its eligible reservation
   ↓
Budget authority views and Accounting intake
~~~

### Scalability

Compute capacity over stable scoped reservation and spend inventory, not recent displayed rows.

### Determinism

Pin cutoff, appropriation/reservation revisions and exact Money; concurrent requests require conditional admission.

### Resource safety

Unknown response recovers original receipt; do not reissue movements or post journals here.

### Errors

ReservationInsufficient, CapacityConflict, EffectUnknown.

### Serialization

Appropriation and reservation IDs, exact approved/committed/spent amounts, receipt and cutoff.

### Testing

**Proposed; NotRun.** USD 100 approved, USD 70 reserved, USD 30 spent from it gives committed 40/spent 30/available 30. New USD 40 request fails; replay does not consume again.


---

## Candidate 109: planned canonical flat-root migration design

# Ownership

This file owns the appropriation control module surface contract for Budgeting `appropriation_control`. The planned target `src/appropriation_control/mod.rs` appears in the [pinned master](../BUDGETING-DESIGN.md) at source line 1206.

The future planned module rust/crates/domains/budgeting/src/appropriation_control/mod.rs is represented here in the existing source companion; no parallel root is introduced. Exact pinned master [placement](../BUDGETING-DESIGN.md) line 1206.

# Does not own

This file does not own statutory mandates, Accounting recognition, Ledger posting, Treasury settlement, source records, grants or reusable mathematical formulas.

# Invariants

Budgeting alone owns available quantities. Under the configured model, available equals approved less active commitments and accepted spending; converting a commitment to spend must consume the same reservation, not reduce availability again. Exceptions require independently approved evidence. A budget control receipt never proves expenditure recognition or settlement. Expose declared child interfaces: `appropriation.rs`, `appropriation_authority.rs`, `appropriation_currency.rs`, `appropriation_definition.rs`, `appropriation_period.rs`, `appropriation_registry.rs`, `appropriation_scope.rs`, `appropriation_status.rs`, `balances/`, `controls/`, `history/`, `operations/`. Importing them does not authorize a mutation. Keep the [existing flat module](appropriation_control.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: Retain supplied appropriation identity, period edition and observed review/outcome metadata as separate records. The existing flat source and compatibility surface remain authoritative until separately qualified migration; a proposal cannot imply a recognized appropriation or available funds. Direct child designs (not source): [appropriation.rs.md](appropriation_control/appropriation.rs.md), [appropriation_authority.rs.md](appropriation_control/appropriation_authority.rs.md), [appropriation_currency.rs.md](appropriation_control/appropriation_currency.rs.md), [appropriation_definition.rs.md](appropriation_control/appropriation_definition.rs.md), [appropriation_period.rs.md](appropriation_control/appropriation_period.rs.md), [appropriation_registry.rs.md](appropriation_control/appropriation_registry.rs.md), [appropriation_scope.rs.md](appropriation_control/appropriation_scope.rs.md), [appropriation_status.rs.md](appropriation_control/appropriation_status.rs.md), [mod.rs.md](appropriation_control/balances/mod.rs.md), [mod.rs.md](appropriation_control/controls/mod.rs.md), [mod.rs.md](appropriation_control/history/mod.rs.md), [mod.rs.md](appropriation_control/operations/mod.rs.md).

# Integration

```text
approved plan or qualified authority and original operation
   ↓
appropriation control module surface
   ↓
Budgeting durable quantitative controls
```

Require qualified scope, current independent authority and owner evidence; report source outcomes without conflating budget, recognition and posting.

# Scalability

No semantic limit is imposed on eligible appropriation control module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `LimitExceeded`, `InsufficientCommitment`, `AuthorityExpired`, `OutcomeUnknown`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `OperationId`, `AuthorityEdition`, `AppropriationId`, `ExpectedRevision`, `Currency`, `Approved`, `Reserved`, `Spent`, `OutcomeReceipt`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy record A1 period P2 has review reference R3 and no commitment receipt; archived and future descriptor views preserve A1/P2/R3, status unresolved and no financial effects. Independently compare caller-facing import names and response fields under both fixture routes.


Apply [C](../BUDGETING-ACCEPTANCE-154.md#c) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/budgeting/src/appropriation_control.rs` to the master-planned future façade `rust/crates/domains/budgeting/src/appropriation_control/mod.rs` (master `rust/crates/domains/budgeting/BUDGETING-DESIGN.md:1206`). The current flat module remains the single active implementation. Current source SHA-256: `1e994323adda0c30d542d206a5fa64f5aafc4ca0871c48e79aa0798298d29c6e`, predecessor design SHA-256: `7d51d4304151b586a38e986d65851a3c6bbb46608431fc3180e55bc83fbcbb4a`. The current owner contract describes: Check exact available scope and qualified budget cut before returning advisory or authorized decision evidence.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 8 of 8 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `appropriation_control.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `create` (L57), `list` (L95), `transact` (L124), `check` (L201).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
appropriation_control flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`appropriation.rs.md`](appropriation_control/appropriation.rs.md) (SHA-256 `c063a891426be2fb9c8a7e1e490fddafc54894f90bd819ce0dca91f6a45f213a`).
- [`appropriation_definition.rs.md`](appropriation_control/appropriation_definition.rs.md) (SHA-256 `98d31476348df10170211dfc519af2c8035c600c16ae6462a1c2c9078fbd57af`).
- [`appropriation_registry.rs.md`](appropriation_control/appropriation_registry.rs.md) (SHA-256 `61b6df187e39ab3e4535ba3a8c905c978524c7865d178732f157550365607ce5`).
- [`appropriation_authority.rs.md`](appropriation_control/appropriation_authority.rs.md) (SHA-256 `191031af0ecf009c110d129d1a77cbc24f2d58f18d9b94be77d0ac0e159ebba9`).
- [`appropriation_scope.rs.md`](appropriation_control/appropriation_scope.rs.md) (SHA-256 `a39ce76ad69e9be0430bf8d8b2c24ce9cd4e8b6f3229c049579206a1ef24a60c`).
- [`appropriation_period.rs.md`](appropriation_control/appropriation_period.rs.md) (SHA-256 `96aa4c19e18beca5a8858e69ca2b8417acd769fe37faf34444a0887d1ca335a7`).
- [`appropriation_currency.rs.md`](appropriation_control/appropriation_currency.rs.md) (SHA-256 `3e167b7e2d6ae31abaaba235997a0a79bbbb8ddb0a04131d06f1a245b1b42aed`).
- [`appropriation_status.rs.md`](appropriation_control/appropriation_status.rs.md) (SHA-256 `5ab153134a32bd9c44d8b6cdb4580f45ff9eb894ff0a0972c78f4789dba76728`).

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

**Proposed EXT142-FACADE-4675 (NotRun).** Compare the pinned `create` declaration at source line 57 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `the_available_figure_is_derived_when_the_appropriation_is_created`, `spending_converts_a_commitment_into_actual_spend`, `exhausting_the_budget_marks_it_and_it_stays_marked`, `an_unknown_transaction_type_is_not_found`, `a_large_appropriation_stays_exact` No source migration, build, or runtime acceptance was performed.
