<!-- Employment-term approval independence; planned design only, no implementation claimed. -->

# Ownership

This file owns check active approval and separately accepted extension.

# Does not own

This file does not own advancing pending offer to active employment.

# Invariants

Manager approval of extension proposal doesn't replace employee acceptance and operative end remains until qualification.

# Integration

~~~text
Proposal revision, approval and acceptance states
   ↓
Employment-term approval independence
   ↓
Employment change gate
~~~

# Scalability

Resolve by original proposal ID.

# Determinism

Pin exact revisions and effective end.

# Resource safety

No approval reuse for new date range.

# Errors

AcceptanceMissing, ScopeMismatch.

# Serialization

Retain both proofs separately.

# Testing

**Proposed; NotRun.** Offered extension not accepted; old end remains.
