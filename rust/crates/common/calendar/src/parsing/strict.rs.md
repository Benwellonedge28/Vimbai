# parsing/strict.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. A day and a moment are read by `read_date` and `read_moment` in `vimbai_common::temporal`, which refuse what is not exact.

<!-- Strict portable temporal parsing; planned design only, no implementation claimed. -->

# Ownership

This file owns profile-specific input parsing with exact precision.

# Does not own

This file does not own legacy parsing and display localization.

# Invariants

Invalid fields remain invalid; do not infer timezone or midnight on bad input.

# Integration

~~~text
Raw value and format profile
   ↓
Strict portable temporal parsing
   ↓
Exact calendar types
~~~

# Scalability

Bound parsing by declared profile and budgets.

# Determinism

Use pinned grammar rather than host locale.

# Resource safety

Check numeric accumulation and reject overflow.

# Errors

InvalidSyntax, MissingZone and UnsupportedPrecision differ.

# Serialization

Record typed output, precision and profile edition.

# Testing

**Proposed; NotRun.** Invalid time never becomes midnight; date-only input stays a date.
