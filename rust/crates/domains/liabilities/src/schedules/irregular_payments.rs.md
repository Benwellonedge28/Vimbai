<!-- Irregular schedule preserves contractual date and denomination; planned design only, no implementation claimed. -->

# Ownership

This file owns qualified principal installments and coverage.

# Does not own

This file does not own paying, changing terms or sourcing rates.

# Invariants

Keep exact admitted installments in contractual dates; no monthly default. Track principal and separate charges, preserve denominations unless authorized conversion supplies a separate view.

# Integration

~~~text
Approved term revision and installments
   ↓
Irregular schedule preserves contractual date and denomination
   ↓
Treasury maturity reader
~~~

# Scalability

Page dates and exact remaining coverage.

# Determinism

Pin calendar and installment IDs.

# Resource safety

Reject missing basis rather than assume par FX.

# Errors

ScheduleMismatch, RateUnavailable, TermsChanged.

# Serialization

Installment/date and component/currency per edition.

# Testing

**Proposed; NotRun.** USD150/250/600 equals 1000 original principal; ZWG500 stays separate absent qualified FX.
