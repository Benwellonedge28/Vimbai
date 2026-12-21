<!-- Prove correction and original independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualified correction projection.

# Does not own

This file does not own Revising source or inventing payment.

# Invariants

Original and approved effect separately readable; compare exact application status.

# Integration

~~~text
Original bill and authorized correction
   ↓
Prove correction and original independently
   ↓
AP report
~~~

# Scalability

Page adjustment refs.

# Determinism

Pin owner cut.

# Resource safety

No silent netting.

# Errors

CorrectionUnqualified.

# Serialization

Original, correction and receipt IDs.

# Testing

**Proposed; NotRun.** Only authorized USD10 correction makes USD100 payable USD90.
