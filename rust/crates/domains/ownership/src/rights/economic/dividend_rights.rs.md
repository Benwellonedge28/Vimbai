<!-- Separate entitlement from actual paid dividend; planned design only, no implementation claimed. -->

# Ownership

This file owns typed economic entitlement and cash evidence links.

# Does not own

This file does not own cash distribution or authorized transfer.

# Invariants

An entitlement, expected distribution, receipt, and posted journal are separate observations

# Integration

~~~text
Qualified rights and external evidence owners
   ↓
Separate entitlement from actual paid dividend
   ↓
Authorized ownership statements
~~~

# Scalability

Page entitlement allocations by scoped holder

# Determinism

Use exact Money on fixed issuer/currency cut

# Resource safety

Do not attach equal external receipt from other issuer

# Errors

ReceiptScopeMismatch

# Serialization

RightId, issuer, exact allocation and independent receipt refs

# Testing

**Proposed; NotRun.** Same USD12 elsewhere never satisfies this USD20 basis.
