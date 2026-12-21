<!-- Legacy equity migration must retain holder and posting links; planned design only, no implementation claimed. -->

# Ownership

This file owns verifying register associations and separate posting claims across migration.

# Does not own

This file does not own activating migration or generating ledger entries.

# Invariants

Matching totals do not prove correct holder assignment, and a migrated label misses posting unless owner evidence qualifies.

# Integration

~~~text
Prior scoped register, staged register and original receipts
   ↓
Legacy equity migration must retain holder and posting links
   ↓
Migration validation gate
~~~

# Scalability

Stream holder and operation keyed comparisons.

# Determinism

Freeze both snapshots and crosswalk.

# Resource safety

Keep originals untouched after any mismatch.

# Errors

WrongHolder, HistoricalReceiptUnverified and MissingMapping differ.

# Serialization

Store prior and proposed IDs and validation evidence.

# Testing

**Proposed; NotRun.** Equal units on swapped holders block migration; prior history stays unchanged.
