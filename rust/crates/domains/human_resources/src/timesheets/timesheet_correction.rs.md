<!-- Approved time correction across Payroll cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns time-entry correction evidence and original lineage.

# Does not own

This file does not own rewriting closed results, posting or moving funds.

# Invariants

Correction names exact prior approved timesheet edition, signed hours/unit and applicable approval. Unapproved corrections have no effect; after close send an original-linked adjustment request only, never overwrite exported hours.

# Integration

~~~text
Approved time and correction approval
   ↓
Approved time correction across Payroll cutoff
   ↓
Payroll intake and time reporting
~~~

# Scalability

Page original/correcting lines at stable cut.

# Determinism

Pin predecessor, original correction identity and cutoff.

# Resource safety

Keep personnel details scoped, use exact hours without inferring scheduled time.

# Errors

TimeBasisChanged, CorrectionUnapproved, PayrollCutClosed.

# Serialization

Scoped worker and records, exact hours and origin refs.

# Testing

**Proposed; NotRun.** 8 scheduled and 7 approved sends 7. +1 approved after close is a new request, not an old run modification.
