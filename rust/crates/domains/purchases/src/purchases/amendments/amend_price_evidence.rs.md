<!-- Amend price proof; planned design only, no implementation claimed. -->

# Ownership

This file owns Record changed purchase price evidence and enforce new approval.

# Does not own

This file does not own Accounting valuation or existing invoice mutation.

# Invariants

Prior approved order terms remain immutable after pricing change

# Integration

~~~text
Approved change request and price evidence
   ↓
Amend price proof
   ↓
Purchase revision and Workflow
~~~

# Scalability

Write one successor and indexes

# Determinism

Canonical digest changes when exact price changes

# Resource safety

Never apply stale price update

# Errors

Missing owner proof blocks active revision

# Serialization

Exact Money and superseded price evidence IDs

# Testing

**Proposed; NotRun.** V1 USD2.50, changed V2 price needs fresh approval
