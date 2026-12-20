<!-- Known-as-of forecast origin; planned design only, no implementation claimed. -->

# Ownership

This file owns observation cutoff and eligible training snapshot.

# Does not own

This file does not own model choice or treating predictions as observed.

# Invariants

Future actuals cannot update an existing origin; held-out data cannot enter fitting

# Integration

~~~text
Forecast origin and observations
   ↓
Known-as-of forecast origin
   ↓
Model fit and replay
~~~

# Scalability

Use indexed bounded reads by cutoff

# Determinism

Freeze origin, source editions and fit split

# Resource safety

Validate availability before forwarding protected observations

# Errors

LateObservation, SplitOverlap and MissingPredictor differ

# Serialization

Origin, training bounds and data revision

# Testing

**Proposed; NotRun.** Origin t2 is unchanged by actual 99 at t3; reject a fit containing held-out data.
