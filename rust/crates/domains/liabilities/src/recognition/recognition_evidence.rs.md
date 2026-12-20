<!-- Keep omitted probability three-valued; planned design only, no implementation claimed. -->

# Ownership

This file owns readiness evidence for recognition proposals.

# Does not own

This file does not own recognition decision.

# Invariants

Absent, invalid and qualified explicit false never default to qualified true

# Integration

~~~text
Policy and obligation evidence owners
   ↓
Keep omitted probability three-valued
   ↓
Accounting decision service
~~~

# Scalability

Validate once by versioned evidence digest

# Determinism

Use exact probability classification from evidence issuer

# Resource safety

No Ledger proposal when evidence missing

# Errors

EvidenceMissing and InvalidEvidence differentiated

# Serialization

EvidenceStatus, ScopeRef and policy revision

# Testing

**Proposed; NotRun.** Legacy result remains readable while missing probability blocks new qualification.
