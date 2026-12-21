<!-- Forecast outcome versus observed actual; planned design only, no implementation claimed. -->

# Ownership

This file owns representing independently typed forecast values, horizon gaps and later actual links.

# Does not own

This file does not own authorizing actions or updating historical model fits.

# Invariants

Publish estimate and independently observed actual as separate records. Missing future value cannot become zero or remove an explicit forecast gap.

# Integration

~~~text
Qualified forecast output and later observed facts
   ↓
Forecast outcome versus observed actual
   ↓
Advisory view
~~~

# Scalability

Page by series and horizon.

# Determinism

Pin original forecast edition and link actual using explicit observation ID.

# Resource safety

Do not auto-act or reveal unrelated scopes.

# Errors

HorizonIncomplete, ActualMissing and QualifiedEstimate differ.

# Serialization

Keep estimates, actual refs, interval status and cutoff separate.

# Testing

**Proposed; NotRun.** After actual 99 arrives at t3, historical t2 remains unchanged and later evaluation references 99 separately.
