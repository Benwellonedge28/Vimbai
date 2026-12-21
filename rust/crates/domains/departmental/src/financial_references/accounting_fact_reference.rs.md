<!-- Reference original finance fact exactly; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify recognized fact under correct cost/profit view once.

# Does not own

This file does not own creating second accounting fact or posting.

# Invariants

USD50 recognized may appear in service/profit views but underlying fact comes once; no posting without independent receipt.

# Integration

~~~text
Qualified original Accounting reference and scoped dimension proofs
   ↓
Reference original finance fact exactly
   ↓
Department reporting
~~~

# Scalability

Dedup by formal owner fact ID.

# Determinism

Pin exact Money and period, not displayed label.

# Resource safety

Do not assume Billing authority.

# Errors

AccountingFactUnverified.

# Serialization

Retain original fact and active scoped view refs.

# Testing

**Proposed; NotRun.** Two views one USD50 recognition fact and no posting.
