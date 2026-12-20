<!-- Scheduled depreciation residual reconciliation; planned design only, no implementation claimed. -->

# Ownership

This file owns conservation of scheduled depreciation amounts and exact remaining carrying value.

# Does not own

This file does not own selecting accounting policy, physical retirement or posting.

# Invariants

Posting and physical state do not follow from a schedule. Approved rounding balances the schedule against its policy residual without treating missing amounts as zero.

# Integration

~~~text
Frozen cost, residual and exact schedule
   ↓
Scheduled depreciation residual reconciliation
   ↓
Schedule review and accounting handoff
~~~

# Scalability

Stream component schedules under bounded resource policy.

# Determinism

Pin period sequence, currency and final residual adjustment policy.

# Resource safety

Maintain both original exact and rounded schedule evidence.

# Errors

ResidualMismatch and PrecisionUnsupported are explicit.

# Serialization

Serialize exact/rounded rows, convention edition and residual check.

# Testing

**Proposed; NotRun.** At USD1,000 cost and USD100 residual, end at USD100 without retirement or posting.
