<!-- Read status by original owner authority; planned design only, no implementation claimed. -->

# Ownership

This file owns Distinct pending and posted outcomes.

# Does not own

This file does not own Mutating books.

# Invariants

A candidate or accepted request cannot show posted without durable Ledger receipt.

# Integration

~~~text
Accounting/Ledger receipt
   ↓
Read status by original owner authority
   ↓
Invoice projection
~~~

# Scalability

Page scoped status.

# Determinism

Freeze owner cut.

# Resource safety

Retain unknown.

# Errors

UnverifiedPosting.

# Serialization

Status and proof class.

# Testing

**Proposed; NotRun.** Crash before owner reply; status unresolved, not posted.
