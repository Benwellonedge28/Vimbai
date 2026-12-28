# Profit allocation math

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

Sharing a profit among partners after salaries and interest on capital. Exact decimals, answered as text with two decimal places. Every line is rounded before it is added, so a statement adds up from its own lines.

| Rule | Where it is tested |
| --- | --- |
| Salary, interest and share of each partner | `partnership_allocation_matches_the_service` |
| The shares add up to the profit, to the cent. Before 2026-12-26 thirds of 100.00 came to 99.99 | `the_shares_of_the_partners_add_up_to_the_profit` |
| Without shares the profit is split evenly | `equal_split_when_no_shares_are_given` |
| A loss is not charged to the partners, and `loss_not_shared` shows it | `a_loss_is_floored_and_the_partners_are_not_charged_it` |
| A partner's own rate of interest counts, and otherwise the one for everybody. It was ignored before 2026-12-26 | `each_partner_earns_the_rate_agreed_for_that_partner` |
| A rate nobody sent is asked for; it used to be 5% | `a_partnership_rate_nobody_agreed_is_asked_for`, in the wire crate |

Pinned source: [rust/crates/calculations/group_accounting/src/partnership.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/calculations/group_accounting/src/partnership.rs). Git blob `90f90965c26fdcfa97085e52c1286d58759eb005`.

**Observed at the pin.** allocate deducts salary and interest, floors residual at zero, uses equal share when all percentages zero and nonempty.

**Implementation and preservation contract.** Preserve legacy no loss allocation and fallback without implying actual partner terms or rights.

**Acceptance and floor.** Equal split if no shares and residual positive; loss produces zero residual while salary/interest preserved.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../../review/BATCH-097-CALCULATIONS-COVERAGE.md).


## Partnership legacy behavior and qualified evidence

### Ownership

This file owns the partnership interface compatibility and its qualified result evidence in this module. The pinned source anchor is `rust/crates/calculations/group_accounting/src/partnership.rs`, line 36. Preserve its existing compatibility behavior.

### Does not own

This file does not own other crates’ authoritative state, external execution or universal rollout approval.

### Invariants

Preserve pinned observable compatibility. allocate deducts salary and interest, floors residual at zero, uses equal share when all percentages zero and nonempty. Keep provenance and qualified result state explicit.

### Integration

~~~text
Scoped owner inputs and pinned module behavior
   ↓
Partnership legacy behavior and qualified evidence
   ↓
Partnership result reader and synthetic compatibility harness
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

**Proposed; NotRun.** Equal split if no shares and residual positive; loss produces zero residual while salary/interest preserved. Verify legacy compatibility separately and do not report an effect absent owner evidence.
