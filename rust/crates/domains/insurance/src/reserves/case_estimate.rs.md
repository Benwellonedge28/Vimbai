<!-- Case estimate revisions; planned design only, no implementation claimed. -->

# Ownership

This file owns immutable case estimate editions tied to assumptions.

# Does not own

This file does not own valuation methodology, recognition or posting.

# Invariants

New assumptions require a distinct reviewable edition and do not overwrite past estimates.

# Integration

~~~text
Claim facts and assumption references
   ↓
Case estimate revisions
   ↓
Reserve reviewer
~~~

# Scalability

Page by claim and cutoff.

# Determinism

Hold exact inputs and assumption edition fixed.

# Resource safety

Append revisions without initiating external effects.

# Errors

MissingAssumptions and StaleReview differ.

# Serialization

Use exact amounts, currency and predecessor and review references.

# Testing

**Proposed; NotRun.** Revise assumptions after saving USD75 and require a new review; no journal follows by default.
