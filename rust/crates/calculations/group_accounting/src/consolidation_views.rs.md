# Legacy independent consolidation views

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The five breakdowns beside the consolidated statement. Before 2026-12-26 they filled in figures of their own; now a missing figure is `null` and named. Amounts are exact decimals, answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Transactions between the companies are added up by type; an unknown type is reported back whole | `eliminations_categorise_by_type_and_report_the_rest` |
| The outside owners' share needs the profit and the equity of the company | `the_outside_share_is_of_the_figures_sent_and_unknown_without_them` |
| Their percentage is the one stated, or else what the group does not own. With neither, the request is refused | `the_outside_percentage_is_what_the_group_does_not_own_and_is_never_guessed` |
| Goodwill needs `consideration_transferred`, `net_identifiable_assets` and, unless the company is owned whole, `fair_value_nci` | `goodwill_is_what_was_paid_above_the_net_assets`, `goodwill_without_the_price_paid_is_unknown_and_not_a_guess` |
| A purchase below the net assets is flagged and not recognised as goodwill | `a_bargain_purchase_is_flagged_and_not_recognised` |
| The translation adjustment is the change of the rate since the start of the period, on the equity. It needs `previous_exchange_rates`; the cumulative one also needs `opening_translation_adjustment` | `the_translation_adjustment_is_the_change_of_the_rate_on_the_equity` |
| A missing or zero exchange rate is refused, unless both currencies are the same | `without_the_earlier_rate_the_adjustment_is_unknown_and_without_a_rate_it_is_refused` |
| Validation says passed only for a check it made. A rule it cannot check is `not_checked`, and then the group is not valid | `a_check_says_what_it_found_and_a_rule_that_was_not_checked_did_not_pass` |

Pinned source: [rust/crates/calculations/group_accounting/src/consolidation_views.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/consolidation_views.rs). Git blob `f696cedf383719864340706fa593e6d91e710d11`.

**Observed at the pin.** JSON breakdowns keep NCI defaults profit500000 equity2500000, fixed acquisition basis and cumulative translation factor1.5.

**Implementation and preservation contract.** Preserve compatibility as explicitly modeled; separate no authoritative group cut, elimination or posting evidence.

**Acceptance and floor.** 20 percent NCI with missing values gives100000/500000 estimates; supplied figures change model, unknown categories remain visible.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Validate from json compatibility boundary

### Ownership

This file owns validate from json existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 297.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned validate from json behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Validate from json compatibility boundary
   ↓
Compatibility reader and independent outcome check
~~~

### Scalability

Page bounded fixture data without inventing a semantic domain cap.

### Determinism

Freeze request scope and edition; preserve source ordering during comparisons.

### Resource safety

Use local fixtures and bounded work, with zero external effects.

### Errors

Keep unsupported scope, missing evidence, incomplete coverage and refused input distinct.

### Serialization

Retain pinned response shape and preserve numeric and identity provenance separately.

### Testing

**Proposed; NotRun.** Run the original validate from json compatibility test at cutoff A and stage a changed fixture version B. The original known result remains at A; report any missing qualification in B independently.
