<!-- Keep forecast explicitly unconfirmed; planned design only, no implementation claimed. -->

# Ownership

This file owns keep forecast explicitly unconfirmed for ForecastCut, method and assumed service dates.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Projection never asserts durable financial effects

# Integration

~~~text
Scoped ForecastCut, method and assumed service dates
   ↓
Keep forecast explicitly unconfirmed
   ↓
Authorized projection review
~~~

# Scalability

Index scoped projection at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior projection and history.

# Serialization

Versioned scope, ForecastCut, method and assumed service dates, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Forecast residual and live status remain distinct.
