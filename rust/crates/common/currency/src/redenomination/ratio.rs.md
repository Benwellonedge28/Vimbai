# redenomination/ratio.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

How many old units made one new unit, as the law states it. This crate keeps the figure and calculates nothing with it.

| Rule | Where it is tested |
| --- | --- |
| Every digit is kept, and nothing or less is refused | `the_figure_is_kept_as_the_law_states_it_and_nothing_is_not_a_ratio` |

<!-- Exact approved redenomination ratio; planned design only, no implementation claimed. -->

# Ownership

This file owns representing a versioned positive exact ratio between distinct currency definitions.

# Does not own

This file does not own quoting FX or rewriting historical documents.

# Invariants

An exact ratio is available only through explicit approved predecessor/successor mapping and effective eligibility; no implicit one-to-one.

# Integration

~~~text
Qualified replacement mapping and ratio evidence
   ↓
Exact approved redenomination ratio
   ↓
Reconciliation view
~~~

# Scalability

Resolve by scoped exact pair and date.

# Determinism

Pin mapping direction and recorded edition.

# Resource safety

Check denominator validity without modifying original.

# Errors

RatioUnavailable and InvalidDirection differ.

# Serialization

Store rational numerator/denominator, source/target IDs and effective period.

# Testing

**Proposed; NotRun.** Two same-name currencies with no approved ratio cannot be treated as 1:1.
