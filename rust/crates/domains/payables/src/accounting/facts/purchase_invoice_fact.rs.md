<!-- Qualify bill intake once; planned design only, no implementation claimed. -->

# Ownership

This file owns Scoped payable source fact.

# Does not own

This file does not own Paying supplier.

# Invariants

Stable creditor and original bill identity bind admission; bytes alone do not open liability.

# Integration

~~~text
Admitted supplier bill
   ↓
Qualify bill intake once
   ↓
Accounting
~~~

# Scalability

Page original revisions.

# Determinism

Pin creditor and digest.

# Resource safety

No duplicate capacity.

# Errors

BillConflict.

# Serialization

Creditor invoice and receipt.

# Testing

**Proposed; NotRun.** USD100 import twice produces one item; same number other creditor distinct.
