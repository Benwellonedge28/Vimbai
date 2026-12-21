<!-- Stream range coverage reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns reconstructing contiguous acknowledged ranges for original scoped stream.

# Does not own

This file does not own opening fresh streams or treating receipt as application.

# Invariants

Duplicate pages do not extend coverage; changing scope prohibits checkpoint reuse.

# Integration

~~~text
Original scoped stream and page evidence
   ↓
Stream range coverage reconciliation
   ↓
Resume planner
~~~

# Scalability

Use ordered compressed ranges and page gaps.

# Determinism

Pin source edition and select next unconfirmed range by coverage.

# Resource safety

Fail before exposing foreign checkpoint data.

# Errors

ScopeMismatch and PageConflict block resume; gaps remain explicit.

# Serialization

Store Stream, Book, source edition, covered ranges and continuation.

# Testing

**Proposed; NotRun.** Reconcile response loss after page two; same-page replay duplicates nothing; switched Book is denied.
