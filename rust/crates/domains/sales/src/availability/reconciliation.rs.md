<!-- Compare qualified availability and actual reservation outcomes; planned design only, no implementation claimed. -->

# Ownership

This file owns Compare qualified availability and actual reservation outcomes.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Same amount different keys cannot recover previous reservation

# Integration

~~~text
Inventory and Sales scoped op receipt facts
   ↓
Compare qualified availability and actual reservation outcomes
   ↓
Sales reconciliation
~~~

# Scalability

Index scoped reconciliation evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay reconciliation without generating duplicate effects

# Resource safety

Validate current access before reading reconciliation data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible reconciliation proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact reconciliation evidence status

# Testing

**Proposed; NotRun.** Loser not copied as winner despite same desired unit
