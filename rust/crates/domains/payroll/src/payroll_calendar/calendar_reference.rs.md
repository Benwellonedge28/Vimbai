<!-- Payroll calendar basis reference; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify original payroll cut calendar proof.

# Does not own

This file does not own creating or reopening period.

# Invariants

Seven approved at cutoff remains original; late hour after cutoff needs independent evidence under different basis.

# Integration

~~~text
Approved calendar/version and cutoff proof
   ↓
Payroll calendar basis reference
   ↓
Run eligibility
~~~

# Scalability

Lookup calendar by exact Book and period.

# Determinism

Pin authoritative cutoff edition.

# Resource safety

No fallback to device-local calendar.

# Errors

CalendarUnverified.

# Serialization

Persist exact calendar ref and cut.

# Testing

**Proposed; NotRun.** Move correction after cutoff and avoid original input mutation.
