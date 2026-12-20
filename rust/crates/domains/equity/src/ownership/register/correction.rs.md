<!-- Link register correction to exact prior row; planned design only, no implementation claimed. -->

# Ownership

This file owns append-only correction and prior snapshot lineage.

# Does not own

This file does not own silent holder swaps or title adjudication.

# Invariants

Require qualified reason and original exact position refs; never rebalance by equal totals

# Integration

~~~text
Authorized register correction evidence
   ↓
Link register correction to exact prior row
   ↓
Historical views
~~~

# Scalability

Operate on indexed affected entries only

# Determinism

Assert previous revision and effective/recorded cuts

# Resource safety

Do not replace original bytes

# Errors

StaleRegisterRevision

# Serialization

CorrectionId, exact before and after position references

# Testing

**Proposed; NotRun.** Attempted swap of equal holders without mapped owner proof fails.
