# currency.rs design contract

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Currencies, rates and conversion.

| Rule | Where it is tested |
| --- | --- |
| A new Book starts with fifteen currencies and no rates, and a conversion without a rate is refused. A Book from before 2026-12-26 keeps its fifteen rates, marked `default` | `a_new_book_has_no_rates_until_someone_states_one` |
| A rate has to be above zero, and a currency is worth one of itself | `a_new_book_has_no_rates_until_someone_states_one` |
| The comparison of a direct with a crossed conversion stops when an amount cannot be read | Not tested in this file; `amount_on` itself is tested in the database part |
| A period holds its whole first and last day, however the caller writes them. Until 2026-12-27 dates were compared as text, and an entry of the first or last day could be left out | `a_period_holds_its_first_and_its_last_day_however_they_are_written` in `rust/crates/common/src/dates.rs` |
| Names and decimal places of the world's currencies come from `vimbai_currency`. They cannot be changed; money of the Book's own has to state its places | `changing_the_symbol_leaves_the_rest_and_a_dollar_keeps_its_cents` |
| Changing one thing leaves the others. Until 2026-12-27 a new symbol emptied the name and set the decimal places to none | same test |
| The catalogue says what has ended on the day it is asked and what came after | `the_catalogue_says_what_is_no_longer_used_and_what_came_after` |
| The catalogue says where each money is used today, as what, and who issues it | `the_catalogue_says_where_money_is_used_and_who_issues_it` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| The catalogue tells the notes and coins, the cash steps, how a currency stands today and where old money can be handed in | `the_catalogue_says_what_cash_there_is_and_where_old_money_goes` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| The catalogue tells the sign, other names and digital forms, and a currency added without a sign gets its own | `the_catalogue_tells_signs_and_other_names` in `rust/apps/api-server/tests/money_of_the_book_http.rs` |
| A money with a `kind` is made by `own_currency.rs` | see that page |
| `GET /currencies/register` says which list is in use and what is missing in it | `new_money_is_taken_from_a_file_and_a_bad_file_changes_nothing` in `rust/apps/api-server/tests/currency_list_update_http.rs` |

**Contract:** TRUST9-039 · **Owner lane:** Consumer-facing adapters and domains · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/banking/src/currency.rs). Pinned path verified. Not a full source, call-site, profile, or runtime review.

## Owned behavior

Bind exact currency metadata and meaning to observation cut, treat rate proof as separately owned.

## Boundary and compatibility

The named service owns its own evidence and orchestration only; no new payment custody, permission, or ledger authority. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BankCurrencyUnknown yields no qualified conversion. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST9-039-A1

Equal numbers with different currencies are distinct typed values. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 112 readiness rider: Name directed quote path and calendar cut

[Review scope](../../../../../review/BATCH-112-IMPORT-CAPTURE-EXPORT-PACKET.md). Existing design and scoped repository observations reconciled in this import, capture and export packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `9c3b784e961a967346b109a45e2ecfe3f73e5d53`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Banking FX reads; quote authority independent

**Typed input and preconditions:** Observed cut, direct/inverse/cross rule version, directed pair, quoted amount and method scale; pinned legacy chooses direct then inverse then USD path..

**Required result:** Keep exact target rounding per qualified method and evidence used for every leg; no settlement implication.

**Failure/no-effect boundary:** No rate fallback without scoped provenance; if exact eligible path missing, no qualified value.

**Acceptance cases (NotRun):**

- B112-18-A: Eligible direct rate suppresses inverse and cross candidates.
- B112-18-B: Where direct missing, explicit inverse/cross path qualifies only with complete quote lineage and matching cut.


## Reconciled implementation contract: Currency

### Ownership

This file owns Currency evidence projection and qualification only.

### Does not own

This file does not own Financing execution, trades, movement, legal rulings, external submission, access grants, or changing independent sources.

### Invariants

Historical Currency mappings remain scoped by original provider context where applicable; display conversions cannot make booked or restricted balances verified available.

### Integration

~~~text
Independent original observations and reviewed relationship metadata
   ↓
Currency
   ↓
Authorized evidence, historical review, reconciliation and advisory consumers
~~~

### Scalability

Page by stable scoped original keys and a qualified cutoff; expose incomplete coverage independent of measure.

### Determinism

Keep original identities, evidence roles, owner revisions, exact quantities and effective/recorded scope distinct.

### Resource safety

Safe Rust only; use bounded work and retained evidence; honor cancellation without any inferred business effects.

### Errors

ScopeMismatch, EvidenceIncomplete, VersionConflict, UnsupportedEdition or NotEvaluated.

### Serialization

Serialize versioned source references, scope and exact typed units; unknown, withheld, zero and unusable remain distinguishable.

### Testing

**Proposed; NotRun.** An account carries placeholder USD 0, observed USD 100 and a USD 20 restriction. Report each separately; do not assert spendable USD 80 without qualified bank availability and the defined basis. Additional module case: Replay unchanged list_currencies response at original scoped cut and compare strengthened qualification independently. Keep missing, exact zero and booked USD100 distinct from USD20 verified available. Expected: Historical Currency mappings remain scoped by original provider context where applicable; display conversions cannot make booked or restricted balances verified available.


---

## Candidate 110: planned canonical flat-root migration design

# Ownership

This file owns the currency module surface contract for Banking `currency`. The planned target `src/currency/mod.rs` appears in the [pinned master](../BANKING-DESIGN.md) at source line 2067.

Future planned module rust/crates/domains/banking/src/currency/mod.rs represented here in the existing flat source companion; no parallel root or runtime migration. [Pinned master](../BANKING-DESIGN.md) line 2067.

# Does not own

This file does not own custody, payment initiation, funds transfers, financial instruments execution, Accounting recognition, posting or external settlement. It records qualified bank observations only.

# Invariants

Read and record only evidence; initiation, custody, execution and legally binding orders are out of scope. Distinguish authorization, instruction, clearing, booked, reversal and externally verified settlement. FX needs qualified direction and source; initial amount cannot prove conversion. Expose declared child interfaces: `account_currency_configuration.rs`, `banking_currency_reference.rs`, `currency_availability.rs`, `currency_precision_reference.rs`, `currency_registry_reference.rs`, `currency_validation.rs`, `legacy_currency_adapter.rs`, `supported_currency_profile.rs`. Import is inert and cannot approve or move money. Keep the [existing flat module](currency.rs) as the only root until a compatibility-tested atomic move; preserve its public imports and legacy response semantics.

Reconciliation rule: The existing flat currency source remains the active root; eight planned direct child contracts retain exact currency metadata, conversion reference and value provenance without implicit new financial effects. Exact direct child designs: `account_currency_configuration.rs.md`, `banking_currency_reference.rs.md`, `currency_availability.rs.md`, `currency_precision_reference.rs.md`, `currency_registry_reference.rs.md`, `currency_validation.rs.md`, `legacy_currency_adapter.rs.md`, `supported_currency_profile.rs.md`.

# Integration

```text
authorized observations from bank/payment sources
   ↓
currency module surface
   ↓
settlement evidence and review
```

Preserve original source identity and scoped operation; provider observation, external settlement, reconciliation, and durable accounting effect are distinct.

# Scalability

No semantic limit is imposed on eligible currency module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before execution. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SettlementUnverified`, `QuoteMissing`, `SourceMissing`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `ObservationId`, `SourceRef`, `InstrumentId`, `OperationId`, `Amount`, `Currency`, `Direction`, `ValueDate`, `SettlementRef`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture EUR0 observed and USD0 observed remain distinct by currency, no conversion evidence inferred; exact eight children and existing imports unchanged.

Apply [F](../BANKING-ACCEPTANCE-157.md#f) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.


<!-- Proposed façade reconciliation; predecessor bytes preserved. -->

# Ownership

This file owns the documentary mapping of the current flat module `rust/crates/domains/banking/src/currency.rs` to the master-planned future façade `rust/crates/domains/banking/src/currency/mod.rs` (master `rust/crates/domains/banking/BANKING-DESIGN.md:2067`). The current flat module remains the single active implementation. Current source SHA-256: `73450c1121e1300eaad82981db7080406162bdb20abf7b0400d213c8c83b4b02`, predecessor design SHA-256: `5e173c933a6769bfd80d26a3263339ac18ef999015a44c9bc7fa26fac010a12b`. The current owner contract describes: Bind exact currency metadata and meaning to observation cut, treat rate proof as separately owned.

The future façade is specified here in place, rather than adding a duplicate `mod.rs.md` beside active flat source. Exact master direct-child design closure: 8 of 8 paths present, inspected and hashed below. This is a proposed migration façade contract, not permission to move source or release runtime behavior.

# Does not own

This file does not own an additional implementation of the module, actual migration or authority change. Preserve the existing owner and all established cross-crate boundaries. Detailed semantics remain in the current flat contract and linked child contracts; the façade coordinates names and stable interface compatibility only.

# Invariants

- One active Rust module path for the existing family. Do not register both flat `currency.rs` and nested `mod.rs` as competing modules; code remains unchanged until the actual implementation migration has its own review and tests.
- Baseline source anchors (observed public or crate-visible declarations, not an assertion of exhaustive call-site compatibility): `list_currencies` (L250), `get_currency` (L268), `create_currency` (L279), `update_currency` (L328), `deactivate_currency` (L349), `list_exchange_rates` (L366), `get_latest_rates` (L385), `rate_as_at` (L399), `get_exchange_rate` (L429), `create_exchange_rate` (L455), `update_exchange_rate` (L487), `historical_rates` (L514), `convert_currency` (L556), `convert_batch` (L582), `triangulate` (L628), `format_amount` (L694), `validate_transaction` (L746), `create_rate_alert` (L801), `currency_stats` (L825).
- Every required direct child is explicitly accounted for. Parent routing may only expose reviewed child interfaces and must preserve existing exported meanings and record identities. A child document's presence is not evidence of execution.

# Integration

```text
existing callers and authoritative owner inputs
    ↓
currency flat-to-planned façade mapping
    ↓
reviewed future child contracts and unchanged owner outputs
```

Exact planned direct children, under the eventual implementation directory:

- [`banking_currency_reference.rs.md`](currency/banking_currency_reference.rs.md) (SHA-256 `5de740f4329cf19f614d6e588bf896471eab074d27a985647e0422f8fbc96ec3`).
- [`account_currency_configuration.rs.md`](currency/account_currency_configuration.rs.md) (SHA-256 `c131f87e3fe94b80237b2ee45b8efafd87c88fca4deb2ae85b5f658675956416`).
- [`supported_currency_profile.rs.md`](currency/supported_currency_profile.rs.md) (SHA-256 `bc46656ae9b64901384afb06f36201e518fca93d980a50349d337b05b8943835`).
- [`currency_availability.rs.md`](currency/currency_availability.rs.md) (SHA-256 `2dc156cb718ecb317a575074fdfa67233463a8f4f94a4e1310cd0be5dba85562`).
- [`currency_validation.rs.md`](currency/currency_validation.rs.md) (SHA-256 `d154fa84d10e12067ba079c1e6c99709c1a17f4f00bfbd206335cae617be5797`).
- [`currency_precision_reference.rs.md`](currency/currency_precision_reference.rs.md) (SHA-256 `232e2f74ccc64cce8e4f930f18394244de4169ce39937cc7523e44ee380692e6`).
- [`currency_registry_reference.rs.md`](currency/currency_registry_reference.rs.md) (SHA-256 `66159ed712cef81fbf5eef6bce0f5f76005bc57d5aa61748403d826a4146980a`).
- [`legacy_currency_adapter.rs.md`](currency/legacy_currency_adapter.rs.md) (SHA-256 `d4a4a3634f33a1304fa37653bae0c317446daacbe7ddfdf63a799d4b5e5ea161`).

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

**Proposed EXT142-FACADE-4642 (NotRun).** Compare the pinned `list_currencies` declaration at source line 250 and all inventoried caller-visible names against the eventual nested façade in an isolated implementation candidate. Check the module-specific behavior described above and the exact child acceptance cases independently; preserve current public paths and qualified outputs, detect missing or duplicated exports, and assert only one Rust module registration is active. Existing local test names observed: `a_fresh_book_deals_in_the_default_currencies`, `a_pair_without_a_stated_rate_is_answered_through_usd`, `an_unstated_pair_with_no_inverse_is_refused_by_name`, `a_conversion_rounds_to_the_targets_decimal_places`, `a_larger_amount_keeps_every_digit_it_was_sent_with`, `thousands_are_separated_the_way_the_shipped_formatter_wrote_them`, `the_newest_rate_for_a_pair_is_the_one_a_conversion_uses`, `the_same_currency_converts_at_parity`, `a_rate_alert_is_answered_without_being_kept`, `a_direction_the_service_does_not_watch_is_refused`, `the_seeded_defaults_are_the_fifteen_the_service_started_with`, `a_currency_named_by_its_code_takes_the_decimal_places_that_money_actually_has` No source migration, build, or runtime acceptance was performed.
