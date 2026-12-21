<!-- Eligibility/service intersection; planned design only, no implementation claimed. -->

# Ownership

This file owns derive candidate civilian claim membership.

# Does not own

This file does not own submitting claims, settlement or posting.

# Invariants

10 candidates, service set seven, eligible set five and intersection four permit a four-ride draft only.

# Integration

~~~text
Versioned agreement, service and eligibility references
   ↓
Eligibility/service intersection
   ↓
Claim review
~~~

# Scalability

Join partitioned scoped IDs without duplicate rides.

# Determinism

Pin exact intersection and policy revision.

# Resource safety

Do not reveal protected rider data.

# Errors

ReceiptMissing and EligibilityUnknown.

# Serialization

Store scoped ride references and exact covered count.

# Testing

**Proposed; NotRun.** Assert four and no financial status from claim acknowledgment.
