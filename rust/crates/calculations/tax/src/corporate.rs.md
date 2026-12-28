# Legacy tax arithmetic and provision

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Tax by brackets, VAT, withholding tax, and the tax set aside for a year. Exact decimals; amounts are answered as text with two decimal places.

| Rule | Where it is tested |
| --- | --- |
| Each bracket taxes only what falls in it | `progressive_zw_brackets` |
| A part is named after its bracket, with two decimal places | `a_part_is_named_after_its_bracket` |
| Withholding tax depends on the country | `withholding_country_rates` |
| A loss of earlier years is used as far as there is income | `provision_loss_carryforward` |

The brackets and rates are fixed; see the readiness register. Nothing outside this crate uses it yet.

Pinned source: [rust/crates/calculations/tax/src/corporate.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/tax/src/corporate.rs). Git blob `0348f37436fc0b96e6edc1434f4f3992ae57789e`.

**Observed at the pin.** calculate_progressive_tax uses brackets; calculate_tax dispatches model by kind; tax_provision distinguishes deferred assets, liabilities and allowance.

**Implementation and preservation contract.** Keep existing default tables, output names and deduction floor. No jurisdictional qualification or posting.

**Acceptance and floor.** Mid-bracket and zero taxable fixtures; isolate allowance reduction of modeled net deferred.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-099-CALCULATIONS-COVERAGE.md).


## Calculate progressive tax compatibility boundary

### Ownership

This file owns calculate progressive tax existing compatibility contract and its new synthetic qualification boundary. Retain the compatibility behavior at pinned source line 53.

### Does not own

This file does not own owner mutations, production work, or qualification of missing records.

### Invariants

Preserve the pinned calculate progressive tax behavior and existing return shape. Treat an observed result, an unavailable source and an unqualified partial result as distinct; compatibility does not supply missing owner evidence.

### Integration

~~~text
Exact pinned synthetic scope, cutoff and local test input
   ↓
Calculate progressive tax compatibility boundary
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

**Proposed; NotRun.** Retain original calculate progressive tax scenario; retry the same mock read under the same explicit edition and compare observed identity. With the original independent source unavailable, do not promote compatibility output to qualified evidence.
