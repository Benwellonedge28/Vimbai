# validation/precision.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. See `precision/minor_units.rs`.

<!-- Currency precision at protected handoff; planned design only, no implementation claimed. -->

# Ownership

This file owns checking owner-qualified precision in scoped operations.

# Does not own

This file does not own recognizing posting or supplying unknown definitions.

# Invariants

Known zero is valid but cannot qualify an unknown currency; compatibility display scale is not allowed as write evidence.

# Integration

~~~text
Typed exact value and authorized currency definition
   ↓
Currency precision at protected handoff
   ↓
Protected owner handoff
~~~

# Scalability

Validate per exact entry with bounded work.

# Determinism

Use pinned definition cut and intended purpose.

# Resource safety

Do not invent FX, default currency or precision.

# Errors

UnknownCurrency and UnsupportedPrecision differ.

# Serialization

Serialize typed currency evidence, exact amount and outcome.

# Testing

**Proposed; NotRun.** Known USD0 stays zero; unknown code with decimal scale still fails posting eligibility.
