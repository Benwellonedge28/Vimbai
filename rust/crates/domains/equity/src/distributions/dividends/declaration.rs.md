<!-- Declared dividends without posting status; planned design only, no implementation claimed. -->

# Ownership

This file owns versioned approved dividend declaration identity and scoped terms.

# Does not own

This file does not own settlement, posting or creating entitlements from a report.

# Invariants

Approved declaration may be reported as declared only. Receipt-unresolved state cannot qualify posted or settled.

# Integration

~~~text
Authorized approval and dividend terms
   ↓
Declared dividends without posting status
   ↓
Equity register and reporting
~~~

# Scalability

Page declarations by issuer and cutoff.

# Determinism

Pin scope, voting approval and declared edition.

# Resource safety

Do not imply external actions from archival views.

# Errors

PendingApproval and PostUnverified differ.

# Serialization

Store approval and terms separately from actual posting or settlement refs.

# Testing

**Proposed; NotRun.** An approved report with declared dividend/no receipt shows declared only.
