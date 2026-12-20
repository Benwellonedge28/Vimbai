<!-- Check imported categories against exact reference dimensions; planned design only, no implementation claimed. -->

# Ownership

This file owns Check imported categories against exact reference dimensions.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

Same classification name different supplier meaning not accepted

# Integration

~~~text
Qualified taxonomy and source version
   ↓
Check imported categories against exact reference dimensions
   ↓
Import preflight
~~~

# Scalability

Index scoped classification validation evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay classification validation without generating duplicate effects

# Resource safety

Validate current access before reading classification validation data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible classification validation proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact classification validation evidence status

# Testing

**Proposed; NotRun.** Swapped vendor-category associations fail
