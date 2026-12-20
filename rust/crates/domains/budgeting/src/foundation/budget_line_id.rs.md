<!-- Dimension-stable line identity; planned design only, no implementation claimed. -->

# Ownership

This file owns opaque identity for distinct scoped budget lines.

# Does not own

This file does not own department membership or ledger chart.

# Invariants

Identity is unique within Book and stable across approved line revisions. Account identity alone cannot collapse multiple department lines.

# Integration

~~~text
Approved line author
   ↓
Dimension-stable line identity
   ↓
Budget register and revision reader
~~~

# Scalability

Resolve scoped identity by index without loading other editions.

# Determinism

Bind Book and immutable line ID; retain dimension revisions separately.

# Resource safety

Reject conflicting identity reuse before allocation.

# Errors

IdentityConflict, WrongScope.

# Serialization

Emit line ID and qualified Book scope independently from account and department IDs.

# Testing

**Proposed; NotRun.** Two lines share account but distinct department IDs, both retrieve; explicit USD0 persists.
