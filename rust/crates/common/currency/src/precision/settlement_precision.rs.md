# precision/settlement_precision.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. A payment is made to the smallest part in `precision/minor_units.rs`, and in cash to the step in `precision/cash_increment.rs`.

<!-- Settlement precision qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns recording permitted settlement increment evidence for the exact currency scope.

# Does not own

This file does not own settling, posting or deriving rules from display.

# Invariants

Settlement precision requires an independently accepted policy and cannot be inferred from display precision or supported storage.

# Integration

~~~text
Qualified settlement policy references
   ↓
Settlement precision qualification
   ↓
Financial assessment adapter
~~~

# Scalability

Resolve exact rule per scope and purpose.

# Determinism

Pin policy edition, time and scoped currency.

# Resource safety

Do not initiate cash movement or round before authorization.

# Errors

MissingSettlementRule and UnsupportedIncrement differ.

# Serialization

Preserve declared increment, scope, basis and approval ref.

# Testing

**Proposed; NotRun.** Two-decimal display alone does not authorize settlement rounding of 123.450001.
