<!-- Rolling Forecast; planned design only, no implementation claimed. -->

# Ownership

This file owns rolling forecast scoped result projection. The pinned owner design declares `src/endpoints/budgeting/rolling_forecast.rs` at line 1814.

# Does not own

This file does not own owner mutations, readiness declaration, qualification beyond source evidence or independent commitment.

# Invariants

Keep horizon and edition explicit, preserving historical forecast and not promoting projections to actuals.

# Integration

~~~text
scoped independently observed owner input
   ↓
Rolling Forecast
   ↓
compatible typed read projection
~~~

# Scalability

No semantic ceiling; use bounded reads, explicit continuation and pressure handling without fabricated completion.

# Determinism

Pin owner cut and evidence edition with stable scope and identity.

# Resource safety

Use safe Rust with bounded resources and keep observation free of owner writes.

# Errors

Return MissingEvidence, Unavailable or PartialCoverage distinctly when applicable.

# Serialization

Record scoped result state and evidence version; distinguish absent and explicit zero.

# Testing

**Proposed; NotRun.** R2 projects USD70 for the month compared to R1 USD60; actual remains unobserved and prior edition retained.
