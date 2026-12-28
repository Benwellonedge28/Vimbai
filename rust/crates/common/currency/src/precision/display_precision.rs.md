# precision/display_precision.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Every digit of an amount is shown, as the owner decided, so there is no shorter form to describe.

<!-- Display-only currency precision; planned design only, no implementation claimed. -->

# Ownership

This file owns formatting values in a declared view with stable precision provenance.

# Does not own

This file does not own selecting finance posting precision or settling differences.

# Invariants

View may show rounded value but must maintain exact source amount separately for machine use.

# Integration

~~~text
Exact value and view convention
   ↓
Display-only currency precision
   ↓
Localized presentation
~~~

# Scalability

Page view output per record.

# Determinism

Pin locale and edition; identical inputs give stable display.

# Resource safety

Never write formatted value over financial source.

# Errors

UnsupportedView and QualifiedDisplay differ.

# Serialization

Keep original amount ref and explicit display scale/choice.

# Testing

**Proposed; NotRun.** Show 123.45 for 123.450001; posting input remains 123.450001.
