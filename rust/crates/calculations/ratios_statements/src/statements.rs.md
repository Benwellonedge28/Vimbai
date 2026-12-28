# Exact statement model and health score

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Address `financial-statements-prepare`.

| Rule | Where it is tested |
| --- | --- |
| Totals, seven ratios and a score | `the_statements_of_a_healthy_company` |
| A weak company is told why | `a_weak_company_is_told_why` |
| Every digit is kept | `long_figures_still_balance` |
| A line that was not sent is named, and is not zero | `a_line_that_was_not_sent_is_named_and_not_zero` |
| Without current debts a company is not short of money | `a_company_without_current_debts_is_not_short_of_money` |

Pinned source: [rust/crates/calculations/ratios_statements/src/statements.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/statements.rs). Git blob `05029f6df182b533871e4a106ae0cc27dac6398d`.

**Observed at the pin.** prepare_statements keeps Money amounts with string JSON and numeric ratios; adapter may default missing current values to1 but explicit zero denominator yields0; score mixes raw and rounded ratios.

**Implementation and preservation contract.** Preserve typed/JSON differences and no issued/audited/ledger assertion from derived view.

**Acceptance and floor.** Equal assets/liabilities123456789012345678902 yield exact equity0; pinned equity string500000 and score93.5; explicit zero ratio0.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Statements compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of statements. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/statements.rs`, line 21. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. prepare_statements keeps Money amounts with string JSON and numeric ratios; adapter may default missing current values to1 but explicit zero denominator yields0; score mixes raw and rounded ratios. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Statements compatibility and qualified results
   ↓
Scoped statements compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Equal assets/liabilities123456789012345678902 yield exact equity0; pinned equity string500000 and score93.5; explicit zero ratio0. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
