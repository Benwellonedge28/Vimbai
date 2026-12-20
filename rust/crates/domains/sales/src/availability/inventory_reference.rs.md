<!-- Keep Inventory-sourced holding references and status at qualified cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Keep Inventory-sourced holding references and status at qualified cut.

# Does not own

This file does not own Contacting external parties, issuing payments, stock movements, ledger postings, or changing a different owner's authority.

# Invariants

A Sales draft is not an Inventory mutation

# Integration

~~~text
Scoped Inventory reference and original op receipt
   ↓
Keep Inventory-sourced holding references and status at qualified cut
   ↓
Order review
~~~

# Scalability

Index scoped inventory reference evidence by source revision and paginate at fixed authorization cut

# Determinism

Use exact typed values and original identity; replay inventory reference without generating duplicate effects

# Resource safety

Validate current access before reading inventory reference data; configured bounds, controlled errors and Safe Rust

# Errors

Missing, stale or incompatible inventory reference proof cannot authorize use or implicit fallback

# Serialization

Typed source ID, Book, revision and exact inventory reference evidence status

# Testing

**Proposed; NotRun.** Original winner recovered once after timeout
