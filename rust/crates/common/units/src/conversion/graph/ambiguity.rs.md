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
