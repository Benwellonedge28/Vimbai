<!-- Measured benefit differs from forecast; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned qualified difference and cohort coverage.

# Does not own

This file does not own promising forecast realization or authorizing spend.

# Invariants

Measure only when approved before/after observations share eligible cohort, unit and basis. Keep forecast separate; a true zero differs from incomparable or absent observations. Corrections produce successor reports.

# Integration

~~~text
Pinned measurements and methodology
   ↓
Measured benefit differs from forecast
   ↓
Benefits register
~~~

# Scalability

Compare population manifests on ordered pages.

# Determinism

Freeze cohort, method, unit and cut.

# Resource safety

No unit conversion or cohort changes without explicit evidence.

# Errors

PopulationChanged, BaselineMissing, MeasureIncomparable.

# Serialization

Benefit/method/observation identity and exact delta state.

# Testing

**Proposed; NotRun.** Forecast 20, like-for-like baseline 70 and after 82 yields 12; changed cohort fails qualification.
