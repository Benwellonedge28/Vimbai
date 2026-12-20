<!-- Separate cash count from available claims; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped drawer comparison.

# Does not own

This file does not own Transferring or authorizing money.

# Invariants

A measured drawer count is not bank liquidity or automatic write-off.

# Integration

~~~text
Independent site count and position
   ↓
Separate cash count from available claims
   ↓
Cash review
~~~

# Scalability

Page sites by Book.

# Determinism

Pin count cut.

# Resource safety

No netting private scopes.

# Errors

CountUnqualified.

# Serialization

Counted expected and exact discrepancy.

# Testing

**Proposed; NotRun.** USD100 counted not pooled with restricted EUR or forecast USD.
