<!-- Match qualified receipt lines to source order lines; planned design only, no implementation claimed. -->

# Ownership

This file owns match qualified receipt lines to source order lines.

# Does not own

This file does not own financial posting, physical procedures or unrelated owner effects.

# Invariants

Receiving edges may not exceed independently accepted quantity.

# Integration

~~~text
Qualified inventory evidence for order receipt matching
   ↓
Match qualified receipt lines to source order lines
   ↓
Scoped receiving reader
~~~

# Scalability

Read the scoped order receipt matching references by stable identity in bounded batches.

# Determinism

Freeze the scoped native IDs and version governing order receipt matching and preserve the original cut.

# Resource safety

Refuse missing scope before adding or exposing order receipt matching evidence.

# Errors

MissingOrderReceiptMatchingEvidence, ScopeMismatch.

# Serialization

Encode match qualified receipt lines to source order lines with distinct owner identity and cut references.

# Testing

**Proposed; NotRun.** Only seven of ten ordered qualify as accepted.
