<!-- Closed-run HR correction lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns compare unchanged original run and independent late correction request.

# Does not own

This file does not own reopening closed payroll, posting or disbursing.

# Invariants

24×USD10 remains USD240; +2h supplies USD20 candidate only with eligible approved evidence.

# Integration

~~~text
Prior run reference, approved hours delta and rate edition
   ↓
Closed-run HR correction lineage
   ↓
Payroll correction view
~~~

# Scalability

Page original and late-correction references separately.

# Determinism

Freeze original cutoff and expected correction revision.

# Resource safety

No duplicate adjustment by status equality.

# Errors

OriginalCutMissing, CorrectionUnverified.

# Serialization

Keep gross and candidate delta as different roles.

# Testing

**Proposed; NotRun.** Verify 240 remains, candidate20 is no settlement/posting.
