<!-- Link distinct qualified note to original item; planned design only, no implementation claimed. -->

# Ownership

This file owns Credit eligibility.

# Does not own

This file does not own Automatically executing refund.

# Invariants

Only accepted scoped owner application changes open balance.

# Integration

~~~text
Issued note and invoice
   ↓
Link distinct qualified note to original item
   ↓
Allocation review
~~~

# Scalability

Index targeted note.

# Determinism

Pin currency and scope.

# Resource safety

No consuming twice.

# Errors

CreditUnqualified.

# Serialization

Note, target and application refs.

# Testing

**Proposed; NotRun.** USD30 approved receipt applied once, separate credit cannot count it again.
