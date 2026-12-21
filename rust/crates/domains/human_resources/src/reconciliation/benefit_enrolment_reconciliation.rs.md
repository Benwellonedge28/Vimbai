<!-- Enrolment overlap and coverage split; planned design only, no implementation claimed. -->

# Ownership

This file owns compare original admissions by plan/worker/interval.

# Does not own

This file does not own inferring coverage from deductions.

# Invariants

January one, overlap refused; later valid nonoverlap independent, no insurer receipt implied.

# Integration

~~~text
Existing enrolment and separate insurer outcome proof
   ↓
Enrolment overlap and coverage split
   ↓
Benefits review
~~~

# Scalability

Page scoped intervals by plan ID.

# Determinism

Use stable original admission IDs and exact dates.

# Resource safety

Disallow double enrolment count and hidden overlap.

# Errors

OverlapConflict, CoverageUnknown.

# Serialization

Capture original exact terms and separately reported coverage.

# Testing

**Proposed; NotRun.** Duplicate overlap stays rejected during reconciliation.
