<!-- Isolate exact account and Book; planned design only, no implementation claimed. -->

# Ownership

This file owns Matching scope.

# Does not own

This file does not own Account mapping authority.

# Invariants

Bind qualified account and effective mapping revision before candidate lookup.

# Integration

~~~text
Account owner mapping
   ↓
Isolate exact account and Book
   ↓
Candidate evaluator
~~~

# Scalability

Page exact account.

# Determinism

Pin mapping edition.

# Resource safety

Redact foreign scope.

# Errors

ScopeMismatch.

# Serialization

Book account and mapping rev.

# Testing

**Proposed; NotRun.** Same masked account in two Books never joins.
