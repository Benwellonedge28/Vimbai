## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is `Share`, `WHOLE` and `ConceptMapping::weighted` in `mappings/mapping.rs`; weights plan and never move money.

<!-- Exact single crosswalk weight; planned design only, no implementation claimed. -->

# Ownership

This file owns a supplied exact rational weight or tagged absence per mapping leg.

# Does not own

This file does not own weight-set completeness or financial allocation.

# Invariants

Missing is distinct from zero; check the exact supported weight interval and denominator.

# Integration

~~~text
Versioned mapping leg
   ↓
Exact single crosswalk weight
   ↓
Weight-set qualification
~~~

# Scalability

Stream independent legs.

# Determinism

Canonicalize equivalent rational inputs.

# Resource safety

Checked exact denominator and resource budget.

# Errors

Missing, OutOfRange and InvalidDenominator differ.

# Serialization

Store rational numerator/denominator or absent tag.

# Testing

**Proposed; NotRun.** Two missing leg weights never become numeric zero or enable rollup.
