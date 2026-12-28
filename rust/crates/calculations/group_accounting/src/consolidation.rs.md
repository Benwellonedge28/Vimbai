# Caller-sourced group model

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A parent and the companies it owns, added up, less what they sold each other. This is the only place for it; the address `/calc/consolidation`, the wire functions and `ratios_statements` all use it. Every figure comes from the caller. Amounts are exact decimals and are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| A figure that was not sent is not made up. Every total that needs it is `null`, and `missing_figures` names the company and the figure | `nothing_is_made_up_for_a_figure_that_was_not_sent`, `an_empty_request_has_no_figures_of_its_own` |
| The cash flow and the long and short term split are added up from the companies, and left out when no company sent them | `the_cash_flow_and_the_split_are_added_up_from_the_companies` |
| Long amounts keep every digit. An unreadable amount, or a percentage outside 0 to 100, is refused | `a_long_amount_keeps_its_cent_and_bad_input_is_refused` |
| The outside owners of a company have their percentage of its whole profit and equity. Until 2026-12-26 they had an average percentage of a profit already reduced | `the_outside_owners_share_the_whole_profit_of_their_company`, `every_company_has_its_own_outside_percentage` |
| The revenue of a company counts in full, like its assets. Until 2026-12-26 only the group's share of it did | `the_outside_owners_share_the_whole_profit_of_their_company` |
| The percentages of the group and the outside owners have to add up to 100 | `every_company_has_its_own_outside_percentage` |

`goodwill_amortization` is only repeated when it was sent, and it is not taken off the profit. `nci_at_fair_value` is answered only when `nci_fair_value` was sent for every company with outside owners. These two have no test for the case where they are sent, except `goodwill_amortization` in `consolidation_answers_in_the_shape_the_service_published`.

Pinned source: [rust/crates/calculations/group_accounting/src/consolidation.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/consolidation.rs). Git blob `cca1fc8106b0b4c21c4784b2cc164b4a22e619aa`.

**Observed at the pin.** consolidate combines supplied parent, weighted subsidiaries, intercompany adjustments and averaged NCI, without fabricated parent/cash-flow/split output.

**Implementation and preservation contract.** Preserve caller-sourced behavior; do not infer verified elimination/perimeter or authorize posting.

**Acceptance and floor.** Vary parent, add a subsidiary and internal sale, compare qualification basis separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Consolidation legacy behavior and qualified evidence

### Ownership

This file owns the consolidation interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/group_accounting/src/consolidation.rs`, line 60. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. consolidate combines supplied parent, weighted subsidiaries, intercompany adjustments and averaged NCI, without fabricated parent/cash-flow/split output. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Consolidation legacy behavior and qualified evidence
   ↓
Consolidation result reader and synthetic compatibility harness
~~~

### Scalability

No semantic limit is imposed on scoped rows. Return capacity or incomplete state rather than silently truncate.

### Determinism

Freeze input edition, identity, applicable units and deterministic ordering at the owner boundary.

### Resource safety

Use safe Rust and bounded work; preserve prior authoritative records on error, stop or unavailable dependencies.

### Errors

Distinguish missing evidence, incompatible inputs, incomplete coverage and dependency unavailable.

### Serialization

Retain the current wire shape for compatibility; keep qualification and provenance explicit and distinguish missing from verified zero.

### Testing

**Proposed; NotRun.** Vary parent, add a subsidiary and internal sale, compare qualification basis separately. Verify legacy compatibility separately and do not report an effect absent owner evidence.
