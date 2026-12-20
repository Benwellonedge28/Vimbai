<!-- Complete Costing pool evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify accountable allocation references.

# Does not own

This file does not own running Costing or creating ledger postings.

# Invariants

USD90 and certified headcount 2:1 require owner outcome 60/30; legacy 45/45 is not measured and partial line not complete.

# Integration

~~~text
Certified driver and final Costing pool receipt
   ↓
Complete Costing pool evidence
   ↓
Departmental statement
~~~

# Scalability

Page pool parts without declaring complete early.

# Determinism

Pin pool/rule/driver editions.

# Resource safety

Legacy response kept distinct with typed qualification.

# Errors

PoolIncomplete and UnqualifiedLegacyResult.

# Serialization

Reference owner amount, edition and sealed coverage.

# Testing

**Proposed; NotRun.** Independent Costing 60/30 qualified; old equal-share remains compatible.
