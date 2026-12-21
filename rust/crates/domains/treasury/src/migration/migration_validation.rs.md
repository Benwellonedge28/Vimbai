<!-- Treasury migration scope parity; planned design only, no implementation claimed. -->

# Ownership

This file owns validating exact currency, Book and fiscal year associations before cutover.

# Does not own

This file does not own activating migration or rewriting old readers.

# Invariants

Matching totals alone cannot prove original currency and fiscal-year associations survived.

# Integration

~~~text
Legacy and staged snapshot crosswalk
   ↓
Treasury migration scope parity
   ↓
Cutover review gate
~~~

# Scalability

Stream keyed comparisons.

# Determinism

Pin snapshots and crosswalk version.

# Resource safety

Leave existing read service active when mismatch exists.

# Errors

MissingMapping, FiscalPeriodMismatch and CurrencyMismatch differ.

# Serialization

Persist compared source/target IDs, mapping edition and qualification state.

# Testing

**Proposed; NotRun.** Swap two equal nominal balances across currencies and fiscal years; prevent cutover.
