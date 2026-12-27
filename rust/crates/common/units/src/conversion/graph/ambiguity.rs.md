# conversion/graph/ambiguity.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. Every unit has one size in the basic units of its dimensions, so there is one way between any two and no graph to check; see `conversion/engine.rs`.

<!-- Competing unit route detection; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying incompatible eligible conversion paths without arbitrary selection.

# Does not own

This file does not own choosing a default factor or mutating registered relations.

# Invariants

Conflicting qualified paths must stay ambiguous unless an explicit scoped policy resolves them. Exact replay uses recorded edition.

# Integration

~~~text
Typed eligible routes and policy revision
   ↓
Competing unit route detection
   ↓
Conversion route selection
~~~

# Scalability

Bound graph exploration without reporting incomplete as unique.

# Determinism

Sort candidate routes by stable IDs for diagnostics only.

# Resource safety

Do not conceal conflicts or compute an unqualified output.

# Errors

CompetingPaths, SearchIncomplete and NoEligiblePath differ.

# Serialization

Record scoped path refs, edition and qualified outcome.

# Testing

**Proposed; NotRun.** Two approved candidate factors disagree; no conversion until qualified resolution.
