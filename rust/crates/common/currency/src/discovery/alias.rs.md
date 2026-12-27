# discovery/alias.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Other names are in `localisation/alternative_name.rs`, and `discovery/search.rs` looks through them.

<!-- Currency display alias never resolves cross-class identity; planned design only, no implementation claimed. -->

# Ownership

This file owns enumeration of contextual currency alias candidates.

# Does not own

This file does not own determining legal tender or setting FX rates.

# Invariants

Case/spacing normalization applies only to alias lookup. Reused names for local and sovereign instruments yield separate qualified candidates, not a single canonical code. Require scoped evidence to select one, and do not create compatibility mappings merely from display text.

# Integration

~~~text
Approved registry and scoped alias query
   ↓
Currency display alias never resolves cross-class identity
   ↓
Callers resolving a canonical currency identifier
~~~

# Scalability

Page candidate sets at the same edition; partial sets cannot prove uniqueness.

# Determinism

Pin namespace, locale and registry vintage on every lookup.

# Resource safety

Ignore unauthorized entries without inferring a privileged match.

# Errors

AliasAmbiguous, CurrencyUnknown, CoverageIncomplete.

# Serialization

Registry cut, normalized alias lookup, explicit candidate IDs and state.

# Testing

**Proposed; NotRun.** Local unit and fiat code share display name: return unresolved candidates; cannot sum or convert.
