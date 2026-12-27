# standards/mappings/legacy.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. The older table in `rust/crates/common/src/iso_currencies.rs` is read by `standards/iso_4217/active.rs`.

<!-- Legacy currency mapping without default equivalence; planned design only, no implementation claimed. -->

# Ownership

This file owns preserving original aliases and approved explicit replacement relations.

# Does not own

This file does not own mandating conversion rate or settling fixed balances.

# Invariants

A shared old/current code name establishes no currency equivalence. Unsupported mappings keep original entries legible.

# Integration

~~~text
Historical code and qualified crosswalk
   ↓
Legacy currency mapping without default equivalence
   ↓
Compatibility adapter
~~~

# Scalability

Page mappings by original issuer and effective interval.

# Determinism

Freeze original code and selected crosswalk edition.

# Resource safety

Historical reads are not migrated automatically by a label match.

# Errors

MappingUnavailable and AmbiguousReplacement differ.

# Serialization

Keep original lexical code and qualified relationship ref separately.

# Testing

**Proposed; NotRun.** Old and replacement names coincide but no map exists; block conversion while preserving original.
