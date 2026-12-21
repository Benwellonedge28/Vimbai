<!-- Profile-specific cost presentation; planned design only, no implementation claimed. -->

# Ownership

This file owns configuration controlling display without owner reclassification.

# Does not own

This file does not own source custody or ledger interpretation.

# Invariants

Profile formatting changes presentation only, retaining exact lineage and ownership

# Integration

~~~text
Qualified cost snapshot and approved profile
   ↓
Profile-specific cost presentation
   ↓
Cost reports
~~~

# Scalability

stream profile views without aggregate duplication

# Determinism

pin display profile revision and underlying cut

# Resource safety

do not recompute from formatted amounts

# Errors

ProfileMissing, CoverageIncomplete

# Serialization

profile revision paired with original source identities

# Testing

**Proposed; NotRun.** Two approved profiles show USD20 differently without changing source or exact amount.
