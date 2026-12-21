<!-- FX translation view inputs; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying exact rate and denomination for an exposure projection.

# Does not own

This file does not own trade execution, hedge placement or source quote approval.

# Invariants

Keep amounts separated without eligible rate. Converted presentation does not alter balances.

# Integration

~~~text
Exact exposures and approved rate reference
   ↓
FX translation view inputs
   ↓
Treasury exposure view
~~~

# Scalability

Fold by currency in bounded batches.

# Determinism

Pin as-of interval, direction and quote source.

# Resource safety

Reject incompatible rates before aggregation.

# Errors

MissingRate, WrongDirection and UnsupportedPrecision differ.

# Serialization

Store original amounts, rate reference and view-only result.

# Testing

**Proposed; NotRun.** USD100 and EUR100 stay distinct without quote; at USD1.20 per EUR, USD220 is presentation only.
