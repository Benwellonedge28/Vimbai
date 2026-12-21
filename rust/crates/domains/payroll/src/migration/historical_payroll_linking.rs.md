<!-- Historical payrun lineage preserved; planned design only, no implementation claimed. -->

# Ownership

This file owns map initial USD240 result and subsequent correction parent link.

# Does not own

This file does not own reconstructing payment from totals.

# Invariants

Later USD20 request retains original 24h frozen and no payment/posting conclusion.

# Integration

~~~text
Legacy run receipt and independent correction lineage
   ↓
Historical payrun lineage preserved
   ↓
Read-only migration validation
~~~

# Scalability

Index stable historical IDs before qualified linking.

# Determinism

Use exact original amount, period and worker reference.

# Resource safety

Do not overwrite initial gross at equal aggregate.

# Errors

LineageMismatch, HistoryIncomplete.

# Serialization

Preserve original and adjustment links separately.

# Testing

**Proposed; NotRun.** Verify original 240 and new 20 proposal in staged view.
