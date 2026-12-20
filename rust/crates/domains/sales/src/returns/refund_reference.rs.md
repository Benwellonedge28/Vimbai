<!-- Sales contract: refund reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Show refund observation link.

# Does not own

This file does not own Initiating refunds.

# Invariants

Qualified receipt and credit note do not by themselves imply refund

# Integration

~~~text
Independent provider observation
   ↓
Sales contract: refund reference
   ↓
Return dashboard
~~~

# Scalability

Scoped lookup per associated payment fact

# Determinism

Maintain original and successor statuses

# Resource safety

No external call from display query

# Errors

Missing proof labels not evidenced

# Serialization

Refund observation status, currency, cut

# Testing

**Proposed; NotRun.** Returned one with credit note and no provider receipt
