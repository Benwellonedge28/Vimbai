<!-- Ambiguous match acceptance fixture; planned design only, no implementation claimed. -->

# Ownership

This file owns isolated assertions for duplicate-looking statement candidates.

# Does not own

This file does not own choosing operational matches or moving funds.

# Invariants

Reference and amount alone cannot select one row; an accepted match blocks reuse.

# Integration

~~~text
Synthetic match candidates
   ↓
Ambiguous match acceptance fixture
   ↓
Banking test suite
~~~

# Scalability

Run fixture permutations in bounded batches.

# Determinism

Expect identical ambiguity under row reordering.

# Resource safety

Use inert storage and no provider calls.

# Errors

Assert ambiguity separately from already assigned.

# Serialization

Record original row IDs and accepted match ref.

# Testing

**Proposed; NotRun.** Two USD30 rows share a reference; never select either automatically.
