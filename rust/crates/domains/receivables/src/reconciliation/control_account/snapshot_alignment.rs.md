<!-- Align debtor and Ledger cut; planned design only, no implementation claimed. -->

# Ownership

This file owns Comparable independent sources.

# Does not own

This file does not own Calculating unsupported differences.

# Invariants

Equal numeric aggregates don't remove wrong debtor identity or cut mismatch.

# Integration

~~~text
AR snapshot and Ledger owner
   ↓
Align debtor and Ledger cut
   ↓
Control report
~~~

# Scalability

Page one frozen vector.

# Determinism

Pin schema/cursors.

# Resource safety

No partial compare as qualified.

# Errors

IdentityMismatch.

# Serialization

Owner proof and scope refs.

# Testing

**Proposed; NotRun.** Two equal USD100 swapped debtors block.
