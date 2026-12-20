<!-- Demand forecast projection by scenario and horizon; planned design only, no implementation claimed. -->

# Ownership

This file owns demand forecast projection by scenario and horizon. The planned target `src/endpoints/inventory/planning/demand_forecast.rs` is declared in its pinned owner design, line 2030.

# Does not own

This file does not own owner mutations, posting, permission changes, or completed implementation claims.

# Invariants

Forecast editions do not become observed stock movements or completed orders.

# Integration

~~~text
Scoped owner evidence or controlled fixture
   ↓
Demand forecast projection by scenario and horizon
   ↓
Qualified result reader or regression harness
~~~

# Scalability

No semantic limit is imposed on scoped records; return explicit incomplete status at configured budgets.

# Determinism

Freeze owner ID, requested edition and source checkpoint; order equal-cut rows by stable scoped ID.

# Resource safety

Use safe Rust. Bound I/O by a caller budget; cancel without recording an owner effect.

# Errors

MissingOwnerEvidence, UnsupportedEdition, IncompleteCoverage. Preserve confirmed prior observations.

# Serialization

Keep evidence state, owner identity and edition distinct; unknown cannot serialize as zero or accepted.

# Testing

**Proposed; NotRun.** Forecast 12 units next period and save revision; owner-confirmed current stock remains unchanged.
