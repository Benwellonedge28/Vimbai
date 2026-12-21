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
