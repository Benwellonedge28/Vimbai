<!-- Original operation result deduplication; planned design only, no implementation claimed. -->

# Ownership

This file owns guard one qualified mutation per stable original intent.

# Does not own

This file does not own retrying downstream or initiating payment.

# Invariants

Lost response to approved correction resolves same original event; changed payload conflicts.

# Integration

~~~text
Scoped operation ID and canonical intent digest
   ↓
Original operation result deduplication
   ↓
Payroll command admission
~~~

# Scalability

Index dedup by Book and effective run.

# Determinism

Compare original digest under owner condition.

# Resource safety

Unknown remains unresolved without fresh IDs.

# Errors

PayloadConflict, OutcomeUnknown.

# Serialization

Store original receipt and admitted revision.

# Testing

**Proposed; NotRun.** Crash after commit and confirm one correction only.
