# validation/resource_budget.rs

## As built, 2026-12-26

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

A budget holds two things: steps of work, which do not come back once spent, and bytes of memory, which do. A calculation asks before it spends.

| Rule | Where it is tested |
| --- | --- |
| All of it can be spent and not one more; a budget of nothing allows only what is free | `the_whole_budget_can_be_spent_and_not_one_more`, `a_budget_of_nothing_allows_only_what_costs_nothing` |
| A refused charge takes nothing | `a_refused_charge_takes_nothing` |
| A cost too large to count is refused, not wrapped round | `a_cost_too_large_to_count_is_refused` |
| More memory than was taken cannot be given back | `memory_comes_back_and_work_does_not` |
| A share set aside for part of the work adds back up when returned (all 1,771 cases up to 20) | `every_split_and_return_adds_back_up` |
| Shares together never exceed the whole, across threads too | `shares_cannot_add_up_to_more_than_the_budget`, `threads_with_a_share_each_never_spend_more_than_the_whole` |
| A share goes back once, and only to where it came from. A second return does not compile, because returning gives the share away | `a_share_goes_back_only_to_the_budget_it_came_from` |
| A step that needs memory only while it runs is refused without it, and gives it back afterwards | `a_passing_step_needs_the_memory_and_then_returns_it` |
| Cancelling stops a budget and every share of it | `cancelling_stops_the_budget_and_every_share_of_it` |

Not here: saving a budget part-way and resuming it later, which belongs to the streaming work that needs it.

<!-- Common resource budget contract; planned design only, no implementation claimed. -->

# Ownership

This file owns the planned `src/validation/resource_budget.rs` responsibility in the Common design. Check allocation/work requirements prior to heavyweight parsing or encoding; exhausted budget is distinct from invalid input. No Rust implementation exists at the planned path at the baseline.

# Does not own

This file does not own postings, business formulas, regulatory policy, access control, persistence or provider selection. It owns no new cryptographic algorithms; no command execution outside the owning service, security authority, or financial effect.

# Invariants

Check allocation/work requirements prior to heavyweight parsing or encoding; exhausted budget is distinct from invalid input. Validate applicable `TypeTag, Presence, ConfiguredBudget, ValidationResult` against caller-declared units and policy before producing a value. Keep exact, approximate and compatibility outcomes distinct. Do not replace a safe compatibility entry point without parity.

# Integration

~~~text
External values and approved constraints
   ↓
Common resource budget contract
   ↓
Exact admitted value or safe diagnostic
~~~

# Scalability

No semantic limit is imposed on admitted mathematical magnitude or total history. Enforce configured digit, byte and work limits at boundaries and report exhaustion ahead of expensive allocation or precision loss.

# Determinism

For identical admitted representation and context return identical logical value or typed failure. Stable ties use the declared ordering, and system clocks, locale and output formatting cannot alter exact primitive semantics.

# Resource safety

Use safe Rust and established libraries. Reject hazardous input sizes before construction, separate approximation/error metadata, and support bounded streaming when applicable.

# Errors

Distinguish `Missing, Invalid or BudgetExceeded` and disallowed implicit defaults. Return sanitized field or type context; failed validation never becomes a numeric zero, empty scope or exact financial value.

# Serialization

Version applicable `TypeTag, Presence, ConfiguredBudget, ValidationResult` and preserve explicit unit, original precision metadata and exact canonical representation. Keep absent, null and zero distinct at the qualified boundary; document compatibility conversion explicitly.

# Testing

**Proposed; NotRun.** **Validation / NotRun.** A blank numeric string, explicit null, zero and digit-budget exhaustion each follow their declared distinct outcome. Configure smaller budget to ensure checks happen before costly construction. Verify the resource budget result tracks its own scoped evidence; an unavailable owner result stays unresolved.
