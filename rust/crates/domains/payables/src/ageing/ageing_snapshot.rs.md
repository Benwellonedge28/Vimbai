<!-- Ageing snapshot coverage across continuation; planned design only, no implementation claimed. -->

# Ownership

This file owns scope-pinned completeness of payable ageing projection.

# Does not own

This file does not own scheduling disbursement or editing payable items.

# Invariants

Read eligible items in one stable snapshot ordered by due date and stable item ID. Preserve totals per exact currency. Missing final page remains incomplete, not empty or fully verified.

# Integration

~~~text
Open-item view and authorized cutoff
   ↓
Ageing snapshot coverage across continuation
   ↓
Ageing and review
~~~

# Scalability

Resumable pages support any logical size.

# Determinism

Freeze cutoff, bucket edition and item order.

# Resource safety

Re-authorize resumption without disclosing old expired scope.

# Errors

Incomplete, ScopeDenied, SnapshotExpired.

# Serialization

Scope, cutoff, policy, cursor and separate coverage.

# Testing

**Proposed; NotRun.** Read 501 items across pages; lost final page reports incomplete rather than verified total.
