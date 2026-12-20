<!-- Partial contribution fulfillment; planned design only, no implementation claimed. -->

# Ownership

This file owns recording defensible partial applications for an original capital request.

# Does not own

This file does not own valuation policy, settlement execution or adjusting original agreement.

# Invariants

Partial evidence applies once to the exact commitment. Remaining amount keeps original owner scope and prior applied evidence stays immutable.

# Integration

~~~text
Capital commitment and qualified application receipts
   ↓
Partial contribution fulfillment
   ↓
Contribution history
~~~

# Scalability

Page scoped partial records.

# Determinism

Pin exact evidence edition and operation keys.

# Resource safety

No automatic collection or inferred unrelated contribution.

# Errors

WrongCommitment, UnqualifiedEvidence and DuplicateConflict differ.

# Serialization

Store original commitment, receipt, exact approved amount and pending remainder.

# Testing

**Proposed; NotRun.** USD60 receipt against USD100 applies once; a separate USD20 loan remains outside capital.
