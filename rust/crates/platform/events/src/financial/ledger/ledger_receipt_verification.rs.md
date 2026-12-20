<!-- Ledger event projection receipt binding; planned design only, no implementation claimed. -->

# Ownership

This file owns matching qualified ledger receipt evidence to one scoped feed event.

# Does not own

This file does not own ledger posting or accounting recognition.

# Invariants

Same operation ID from a different Book cannot qualify a Posted marker.

# Integration

~~~text
Event and owner receipt
   ↓
Ledger event projection receipt binding
   ↓
Scoped ledger feed
~~~

# Scalability

Batch bounded lookups within scope.

# Determinism

Pin event, operation, Book and receipt identity.

# Resource safety

No cross-Book existence disclosure from failures.

# Errors

MissingReceipt, ScopeMismatch and EvidenceConflict leave event unqualified.

# Serialization

Keep candidate event and durable receipt refs separate.

# Testing

**Proposed; NotRun.** With same operation ID but wrong Book, never project Posted; only matching owner receipt qualifies it.
