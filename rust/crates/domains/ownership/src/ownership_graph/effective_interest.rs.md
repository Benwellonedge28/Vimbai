<!-- Qualified economic path participation; planned design only, no implementation claimed. -->

# Ownership

This file owns composing exact path economic interest for a qualified scoped graph.

# Does not own

This file does not own proving legal control or granting access.

# Invariants

A complete policy-qualified path may be computed; unresolved loops or unsupported duplicates mark affected rollup incomplete.

# Integration

~~~text
Frozen ownership graph and validated path evidence
   ↓
Qualified economic path participation
   ↓
Economic interest view
~~~

# Scalability

Bound traversal without silently discarding unfinished paths.

# Determinism

Pin graph and policy editions, canonical ordered edges.

# Resource safety

No automatic control decision or scope expansion.

# Errors

CircularPath, IncompleteCoverage and UnsupportedDedup differ.

# Serialization

Store exact result or unresolved state with path refs and portfolio scope.

# Testing

**Proposed; NotRun.** A 1/2 B and B 1/2 C gives 1/4 economic interest, not control; unresolved loop blocks certainty.
