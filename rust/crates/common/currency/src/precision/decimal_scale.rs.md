# precision/decimal_scale.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. It is `MinorUnits::Decimal` in `precision/minor_units.rs`.

<!-- Exact declared scale representation; planned design only, no implementation claimed. -->

# Ownership

This file owns binding a currency scale convention to the exact representation context.

# Does not own

This file does not own authorizing settlement rounding or mutating stored value.

# Invariants

Display scale of two decimals must never rewrite a qualified six-decimal amount. Unsupported working precision is typed.

# Integration

~~~text
Exact value and decimal scale convention
   ↓
Exact declared scale representation
   ↓
Persistence and presentation adapters
~~~

# Scalability

Process independent values without a semantic count cap.

# Determinism

Pin scale purpose and policy edition.

# Resource safety

Use checked value handling; no float fallback.

# Errors

UnsupportedPrecision and MissingScale differ.

# Serialization

Serialize exact coefficient, scale, currency and convention edition.

# Testing

**Proposed; NotRun.** Store 123.450001 unchanged even when a two-decimal view is 123.45.
