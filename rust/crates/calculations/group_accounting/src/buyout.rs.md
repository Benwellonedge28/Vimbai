# Buyout and super-profit goodwill

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Paying out a partner who leaves, and goodwill from profits above the normal return. Exact decimals, answered as text with two decimal places. The difference is shared among the partners who stay so that the parts add up to it, to the cent.

| Rule | Where it is tested |
| --- | --- |
| The settlement and its parts | `retirement_settlement_matches_the_service` |
| Goodwill from the profit above the normal return | `super_profit_goodwill_matches_the_service` |
| Part of a year counts | `goodwill_can_be_paid_for_part_of_a_year` |
| The normal return and the years are asked for; without them it used to be 0% over 3 years | `a_partnership_rate_nobody_agreed_is_asked_for`, in the wire crate |

Pinned source: [rust/crates/calculations/group_accounting/src/buyout.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/buyout.rs). Git blob `899b7e12e6f901c11c2db666f02c70ca5bb1530c`.

**Observed at the pin.** settle compares payable versus agreed payment, distributes difference across normalized shares; goodwill uses average profit less return on capital times years.

**Implementation and preservation contract.** Keep difference vs gain/loss sign and zero-share handling; no payout approval or title transfer.

**Acceptance and floor.** Paying10 above payable yields gain_or_loss+10 difference−10; zero years and zero-share paths.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Buyout compatibility and qualified results

### Ownership

This file owns the source-backed compatibility requirements and scoped output semantics of buyout. The pinned source anchor is `rust/crates/calculations/group_accounting/src/buyout.rs`, line 10. Preserve its existing compatibility behavior.

### Does not own

This file does not own other owner state, an external provider operation, Accounting approval, or execution of an investment, purchase, settlement, posting, or filing.

### Invariants

Preserve legacy observations as distinct compatibility behavior. settle compares payable versus agreed payment, distributes difference across normalized shares; goodwill uses average profit less return on capital times years. A synthetic fallback or incomplete basis must be identifiable and cannot become a qualified externally owned effect.

### Integration

~~~text
Typed synthetic cases with explicit effective cutoff and evidence version
   ↓
Buyout compatibility and qualified results
   ↓
Scoped buyout compatibility harness and independently qualified result reader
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

**Proposed; NotRun.** Pin this synthetic compatibility case: Paying10 above payable yields gain_or_loss+10 difference−10; zero years and zero-share paths. Compare the qualified projection without applying an external effect; preserve any legacy fallback as explicitly unqualified.
