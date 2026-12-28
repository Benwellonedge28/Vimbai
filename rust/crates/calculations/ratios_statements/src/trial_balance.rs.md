# Trial balance and proposed adjustment

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Addresses `trial-balance-generate`, `trial-balance-from-ledgers`, `trial-balance-validate`, `trial-balance-classification-summary` and `trial-balance-adjusted`. These work on a list the caller sends. The trial balance of a Book comes from its ledger.

| Rule | Where it is tested |
| --- | --- |
| An account stands on the side it has more on | `a_book_agrees_and_one_that_has_gone_past_zero_changes_sides` |
| Two sides agree to the last digit or not at all | `less_than_a_cent_is_still_a_difference` |
| An amount that cannot be read is refused | `a_list_and_amounts_that_can_be_read_are_needed` |
| Two totals beside each other; both are needed | `two_totals_beside_each_other` |
| Each kind comes to what is left of it: a loan of 400 with 100 paid back is 300. It was 500 before. Accounts of no known kind are named | `each_kind_comes_to_what_is_left_of_it` |
| An adjustment goes to the first account of its name, or makes one | `an_adjustment_goes_to_the_first_account_of_its_name` |

Pinned source: [rust/crates/calculations/ratios_statements/src/trial_balance.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/ratios_statements/src/trial_balance.rs). Git blob `07550b71da04566028ad604d25b71071bc2c6347`.

**Observed at the pin.** generate, validate, classification_summary and adjusted consume JSON. Natural side asset/expense debit and others credit; overdraw opposite column; classification sums displayed columns; first match adjusts.

**Implementation and preservation contract.** Keep corrected sign and duplicate ordering; classification total not net balance or posting proof.

**Acceptance and floor.** Cash500/payables500 Agree; 400 credit+100 debit liability total500; duplicate-name adjustment first only.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-100-CALCULATIONS-COVERAGE.md).


## Trial balance compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of trial balance. The pinned source anchor is `rust/crates/calculations/ratios_statements/src/trial_balance.rs`, line 31. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. generate, validate, classification_summary and adjusted consume JSON. Natural side asset/expense debit and others credit; overdraw opposite column; classification sums displayed columns; first match adjusts. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Trial balance compatibility and qualified results
   ↓
Scoped trial balance compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Cash500/payables500 Agree; 400 credit+100 debit liability total500; duplicate-name adjustment first only. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
