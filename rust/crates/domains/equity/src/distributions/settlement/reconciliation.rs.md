<!-- Settlement amounts independent of legacy paid status; planned design only, no implementation claimed. -->

# Ownership

This file owns tying independently verified distributions to original declared obligations.

# Does not own

This file does not own moving funds or interpreting journal text as a ledger receipt.

# Invariants

Confirmed partial payment reduces outstanding only against matching scope and currency. Legacy paid remains a historical label.

# Integration

~~~text
Declared distribution and validated provider receipt
   ↓
Settlement amounts independent of legacy paid status
   ↓
Settlement status review
~~~

# Scalability

Page original distribution and allocation references.

# Determinism

Pin original obligation/recipient and receipt IDs.

# Resource safety

Read-only reconciliation and no notification or payouts triggered.

# Errors

Partial, Unverified and ConflictingReceipt differ.

# Serialization

Store exact declared/confirmed/outstanding and historical label separately.

# Testing

**Proposed; NotRun.** USD100 legacy paid with USD60 independently verified leaves USD40 unsettled.
