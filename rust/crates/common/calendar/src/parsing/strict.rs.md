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
