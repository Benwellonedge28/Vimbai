<!-- Approved-time submission trace; planned design only, no implementation claimed. -->

# Ownership

This file owns record exact submitted HR input and retained owner state.

# Does not own

This file does not own calculating pay or posting.

# Invariants

Seven qualified hours at original cut are submitted; later +1 correction needs distinct proposal.

# Integration

~~~text
Approved HR time evidence and Payroll admission ref
   ↓
Approved-time submission trace
   ↓
HR status and review
~~~

# Scalability

Page submissions by original scoped identity.

# Determinism

Pin input edition and cutoff.

# Resource safety

Do not infer apply from sent label.

# Errors

SubmissionUnverified, ApplyUnknown.

# Serialization

Record exact original input ref and owning result if present.

# Testing

**Proposed; NotRun.** Show seven submitted and later one pending separately.
