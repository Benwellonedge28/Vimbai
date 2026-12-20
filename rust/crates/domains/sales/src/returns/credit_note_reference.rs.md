<!-- Sales contract: credit note reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Link credit note independently.

# Does not own

This file does not own Accounting postings and cash refunds.

# Invariants

Credit not equivalent to settlement

# Integration

~~~text
Issued credit note and return evidence
   ↓
Sales contract: credit note reference
   ↓
Returns projection
~~~

# Scalability

Index by note and original sale

# Determinism

Idempotent owner evidence linking

# Resource safety

Don't treat draft note as issued

# Errors

Unknown note status remains pending

# Serialization

Note number, revision and source proof

# Testing

**Proposed; NotRun.** Issued credit does not claim refunded
