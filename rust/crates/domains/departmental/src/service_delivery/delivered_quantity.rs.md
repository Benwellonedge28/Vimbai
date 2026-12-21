<!-- Qualified delivered quantity; planned design only, no implementation claimed. -->

# Ownership

This file owns count provider-delivered units independently of acceptance.

# Does not own

This file does not own creating finance claims.

# Invariants

7 delivered of 10 requested; six accepted separately, fourth not accepted.

# Integration

~~~text
Provider delivery evidence and current Q revision
   ↓
Qualified delivered quantity
   ↓
Departmental delivery view
~~~

# Scalability

Page exact covered source parts.

# Determinism

Pin source unit, beneficiary and revision.

# Resource safety

Different beneficiary status cannot count.

# Errors

DeliveryScopeMismatch.

# Serialization

Serialize requested, delivered and accepted roles.

# Testing

**Proposed; NotRun.** Verify 10/7/6 and no debit.
