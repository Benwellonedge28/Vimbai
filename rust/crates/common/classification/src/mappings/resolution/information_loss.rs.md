## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is `MappingRelation::Broader` and `Partial`, which say that the target is not the same thing.

<!-- Mapping information-loss outcome; planned design only, no implementation claimed. -->

# Ownership

This file owns recording when an eligible relation cannot preserve required source meaning in the target.

# Does not own

This file does not own declaring acceptable loss policy or coercing to exact match.

# Invariants

Partial or broader relation must not become exact or authorize extensive aggregation without approved policy.

# Integration

~~~text
Scoped mapping relation and requested use
   ↓
Mapping information-loss outcome
   ↓
Classification output
~~~

# Scalability

Process relations in bounded pages.

# Determinism

Freeze scheme/crosswalk editions and requested intended use.

# Resource safety

Withhold unqualified downstream action rather than choosing first match.

# Errors

LossUnqualified and PartialRelation differ from Exact.

# Serialization

Encode relation scope and review/disposition metadata.

# Testing

**Proposed; NotRun.** A source spanning two targets stays lossy/unresolved without allocation evidence.
