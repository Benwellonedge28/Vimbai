<!-- Sales contract: invoice reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Present invoice link and qualified status.

# Does not own

This file does not own Receipt recognition and Ledger.

# Invariants

Indexed paid label never proves posting

# Integration

~~~text
Invoicing and separate Ledger results
   ↓
Sales contract: invoice reference
   ↓
Sales status projection
~~~

# Scalability

Batch lookup by scoped invoice IDs

# Determinism

Preserve independent status cuts

# Resource safety

Don't expose other Book refs

# Errors

Unknown posting remains unknown

# Serialization

Invoice id, status and separate JournalRef

# Testing

**Proposed; NotRun.** Paid with journal posted false remains not posted
