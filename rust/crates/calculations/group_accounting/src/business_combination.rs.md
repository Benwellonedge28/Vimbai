# JSON purchase-price allocation

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

The same sharing for the address `/calc/business-combination-acquire`. Exact decimals, answered as text.

| Rule | Where it is tested |
| --- | --- |
| Liabilities count as positive amounts owed, whichever sign was sent | `liabilities_enter_as_absolute_values` |
| Amounts keep every digit. One that cannot be read is refused; before 2026-12-26 any amount sent as text counted as zero | `a_large_deal_keeps_its_cent_and_an_unreadable_amount_is_refused` |
| Costs of the purchase are reported and not taken off the goodwill | `acquisition_costs_are_reported_but_not_deducted_from_goodwill` |
| The price and every fair value are needed, since 2026-12-27. Costs, later payments and the share of others may be left out | `a_purchase_without_its_price_is_refused` |

Pinned source: [rust/crates/calculations/group_accounting/src/business_combination.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/business_combination.rs). Git blob `3aa912560b16a08a4c0e9a43e15f846f49c08ab7`.

**Observed at the pin.** acquire uses tangible/intangible assets, absolute liabilities and consideration/NCI, reports acquisition cost separately and floors divisor at1.

**Implementation and preservation contract.** Keep old raw goodwill and optional suppression, no verified accounting or compliance.

**Acceptance and floor.** Liability +20 versus −20 same net assets; zero assets finite, acquisition cost changes separate field.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Business combination compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of business combination. The pinned source anchor is `rust/crates/calculations/group_accounting/src/business_combination.rs`, line 17. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. acquire uses tangible/intangible assets, absolute liabilities and consideration/NCI, reports acquisition cost separately and floors divisor at1. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Business combination compatibility and qualified results
   ↓
Scoped business combination compatibility harness and independently qualified result reader
~~~

### Scalability

No semantic limit is imposed on valid inputs. Process exact values according to an explicit work budget; surface incomplete scope without hiding rows.

### Determinism

Use versioned input, exact units, deterministic ordering and an explicit legacy-versus-qualified policy. Use the caller-supplied cutoff and preserve exact decimals.

### Resource safety

Use safe Rust and bounded memory. Run only synthetic compatibility fixtures; do not dispatch external orders or modify independently owned records.

### Errors

Keep absent basis, unsupported unit, qualified exact zero and source unavailability distinct; retain the original compatibility outcome.

### Serialization

Keep the existing supported wire shape; qualify scope, owner provenance and exact units independently from the legacy projection.

### Testing

**Proposed; NotRun.** Pin this synthetic compatibility case: Liability +20 versus −20 same net assets; zero assets finite, acquisition cost changes separate field. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
