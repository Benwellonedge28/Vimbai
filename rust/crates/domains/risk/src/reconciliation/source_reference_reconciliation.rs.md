<!-- Risk source relationship parity; planned design only, no implementation claimed. -->

# Ownership

This file owns checking that every staged risk record retains its exact original evidence link.

# Does not own

This file does not own executing migration or overwriting the evidence owner.

# Invariants

Identical risk counts do not establish integrity when evidence links were swapped.

# Integration

~~~text
Frozen source and staged risk record identities
   ↓
Risk source relationship parity
   ↓
Migration quality gate
~~~

# Scalability

Stream ordered scoped relation comparisons.

# Determinism

Pin original evidence revision and crosswalk.

# Resource safety

Do not publish protected related evidence in external diagnostics.

# Errors

BrokenLink, ScopeMismatch and IncompleteVerification differ.

# Serialization

Store expected and actual scoped evidence links and match status.

# Testing

**Proposed; NotRun.** Swap evidence between two same-count risk records and reject cutover.
