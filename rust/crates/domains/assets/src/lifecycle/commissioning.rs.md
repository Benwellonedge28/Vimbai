<!-- Record independent commissioning fact; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative in-service readiness decision.

# Does not own

This file does not own depreciation or journal authority.

# Invariants

Commissioning has own observed time and evidence, independent of value and acquisition

# Integration

~~~text
Asset inspection signoff
   ↓
Record independent commissioning fact
   ↓
Authorized lifecycle reader
~~~

# Scalability

Index service events by AssetId and effective date

# Determinism

Record original evidence revision and accepted zone

# Resource safety

No automatic state transition on incomplete evidence

# Errors

CommissioningEvidenceMissing

# Serialization

AssetId, inspection receipt, effective date, event ID

# Testing

**Proposed; NotRun.** Valid inspection creates one fact; reaching residual value does not retire or post.
