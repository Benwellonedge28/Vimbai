<!-- Evaluate exact effectivity at qualified cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Evaluate exact effectivity at qualified cut.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Old valid quote does not become invalid only because next version exists

# Integration

~~~text
Issued terms and trusted cutoff
   ↓
Evaluate exact effectivity at qualified cut
   ↓
Quote intake
~~~

# Scalability

Index scoped price validity evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay price validity without generating duplicate effects

# Resource safety

Validate current access before reading price validity data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible price validity proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact price validity evidence status

# Testing

**Proposed; NotRun.** V1 valid accepted40 after V2 price45
