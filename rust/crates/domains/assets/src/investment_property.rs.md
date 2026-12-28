# investment_property.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Property that is held to be let or to grow in value (IAS 40).

| Rule | Where it is tested |
| --- | --- |
| A change in fair value is profit or loss, less what was added and plus what was sold | `a_change_in_value_is_profit_or_loss` |
| The rent and the costs are shared by value, and the shares come to the whole | `the_shares_of_the_rent_come_to_the_rent` |
| A property without a value is refused by name | `a_property_nobody_valued_is_named` |
| By cost, one more year comes off, by life or by rate | `one_more_year_comes_off_the_cost` |
| Only a property with `disposal_proceeds` was sold. Until 2026-12-27 each was sold for a tenth above its cost | `only_what_was_sold_has_a_gain` |
| Nothing is written off twice, and land never | `a_property_is_never_written_off_twice_and_land_never` |
| What the business used itself takes a gain to other comprehensive income and a loss to profit or loss; stock takes both to profit or loss | `where_the_change_goes_depends_on_what_the_property_was` |
| A property that leaves does so at its value, or unchanged when the company goes by cost | `a_property_that_leaves_does_so_at_what_it_is_worth` |
| A transfer between two uses that are not investment is refused | `a_transfer_that_is_none_is_refused` |
| The level says how a value was found and has to be sent. It was guessed from the size until 2026-12-27 | `the_level_is_how_a_value_was_found_and_not_its_size` |
| Yields, the implied value and the growth | `what_a_property_earns_for_what_it_is_worth` |
| Costs nobody sent are named; they were three tenths of the rent | `costs_nobody_sent_are_not_guessed` |

**Contract:** TRUST8-045 · **Owner lane:** Assets · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/assets/src/investment_property.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Track property status and source rights; require approved valuation method and exact date before proposing recognized revaluation.

## Boundary and compatibility

Assets owns the scoped asset register and lifecycle observations; Accounting owns interpretation, and Ledger authority confirms postings. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

InvestmentPropertyQuoteStale refuses unrelated valuation. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-045-A1

Valuation for other property or date cannot be applied based on matching value. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 114 readiness rider: Do not certify modeled property proceeds as actual

[Review scope](../../../../../review/BATCH-114-PURCHASE-PAYABLES-PACKET.md). Existing design and scoped repository observations reconciled in this purchase and payables packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `8fb13aae9844418d0d52bcb3cf30516f2ce81cfd`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Assets analysis

**Typed input and preconditions:** PropertyId, model revision, observation basis and independent receipt; pinned legacy analysis uses fixed illustrative inputs and cost-based disposal model..

**Required result:** Retain modeled output as Forecast/Illustration and append separately verified actual disposition when eligible.

**Failure/no-effect boundary:** No provider cash, title transfer or journal inferred from a model.

**Acceptance cases (NotRun):**

- B114-23-A: Cost-based multiplier example remains forecast.
- B114-23-B: Qualified observed disposal creates separate historical result without overwriting model run.


## Reconciled implementation contract: Current property measurement evidence

### Ownership

This file owns Current property measurement evidence as an exact, scoped administrative record.

### Does not own

This file does not own Ledger posting, external actions, ownership change or live authority.

### Invariants

Pinned fair-value projection carries forward the last reporting measurement when the current value key is absent. Preserve the legacy display but qualify a current result only with the exact property and measurement edition; a carry-forward can never certify a zero change.

### Integration

~~~text
Assets owner evidence
   ↓
Current property measurement evidence
   ↓
Current property measurement evidence consumer with a pinned Book scope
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

**Proposed; NotRun.** An opening USD100 with missing current measurement stays USD100 in legacy display with no reported gain; qualified projection is incomplete. An independently supplied current USD100 yields verified zero change in the projection, not a posted journal.


## Reconciled future split — documentation only (NotRun)

Pinned active flat source `rust/crates/domains/assets/src/investment_property.rs` remains sole present module. No source relocation or parallel module is authorized. Preserve existing exports and all predecessor bytes.

Exact plan: [rust/crates/domains/assets/ASSETS-DESIGN.md:489](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/assets/ASSETS-DESIGN.md#L489).

Keep property classification, source edition, supplied measurement and custody/title references independently.

Exact verified immediate companions: `rust/crates/domains/assets/src/investment_property/classification.rs.md`, `rust/crates/domains/assets/src/investment_property/cost_model.rs.md`, `rust/crates/domains/assets/src/investment_property/derecognition.rs.md`, `rust/crates/domains/assets/src/investment_property/fair_value_model.rs.md`, `rust/crates/domains/assets/src/investment_property/mixed_use.rs.md`, `rust/crates/domains/assets/src/investment_property/recognition.rs.md`, `rust/crates/domains/assets/src/investment_property/subsequent_measurement.rs.md`, `rust/crates/domains/assets/src/investment_property/transfers.rs.md`.

Original acceptance trace: `rust/crates/domains/assets/ASSETS-ACCEPTANCE-171.md#a01`. Proposed isolated acceptance (NotRun): Two toy property records share address label but distinct asset IDs and mixed-use classification editions, one lacks source evidence. Reader preserves distinction without recognizing a new property.

## Preserved archived future-split contract (NotRun)

### Ownership

This file owns the investment property module surface contract for Assets `investment_property`. The planned target `src/investment_property/mod.rs` appears in the [pinned master](../ASSETS-DESIGN.md) at source line 489.

### Does not own

This file does not own Inventory movements, biological processes, equipment control, payment execution, Accounting recognition or ledger posting.

### Invariants

Class, physical custody, economic ownership and recording scope are distinct. Use stable IDs and sourced classification; a reference or possession alone does not establish title. Expose the mapped local interfaces: `classification.rs`, `cost_model.rs`, `derecognition.rs`, `fair_value_model.rs`, `mixed_use.rs`, `recognition.rs`, `subsequent_measurement.rs`, `transfers.rs`. Importing the module commits nothing and changes no authority. Keep the [existing flat module](investment_property.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

### Integration

```text
authorized asset purchase or ownership evidence
   ↓
investment property module surface
   ↓
asset register and measurement intake
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

### Scalability

No semantic limit is imposed on eligible investment property module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

### Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

### Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

### Errors

Return `OwnershipUnverified`, `ClassUnsupported`, `ScopeMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

### Serialization

Version `asset_id`, `component_id`, `ownership_ref`, `class_edition`, `use_start`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

### Testing

Apply [A01](../ASSETS-ACCEPTANCE-171.md#a01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
