<!-- Terms hours distinct from actual hours; planned design only, no implementation claimed. -->

# Ownership

This file owns retain scheduled contractual hours native units.

# Does not own

This file does not own disbursing remuneration.

# Invariants

8 scheduled from terms but 7 independently approved; actual input seven only.

# Integration

~~~text
Versioned work arrangement and approved attendance proof
   ↓
Terms hours distinct from actual hours
   ↓
Time evidence intake
~~~

# Scalability

Page role-specific totals per period.

# Determinism

Keep native duration basis and source edition.

# Resource safety

No contract schedule fallback for approved time.

# Errors

ApprovedHoursMissing.

# Serialization

Keep scheduled and approved measures separately.

# Testing

**Proposed; NotRun.** Eight schedule doesn't create eighth payroll hour.
