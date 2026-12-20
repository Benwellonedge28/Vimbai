<!-- Run review evidence does not initiate action; planned design only, no implementation claimed. -->

# Ownership

This file owns track qualified run review scope only with independent input refs.

# Does not own

This file does not own creating account, running real pay or posting.

# Invariants

HR appointment with no run proof or review receipt remains only appointment outcome.

# Integration

~~~text
Draft run and manual reviewer decision evidence
   ↓
Run review evidence does not initiate action
   ↓
Payroll status
~~~

# Scalability

Page authorized original review records.

# Determinism

Pin run edition and subject refs.

# Resource safety

Do not use success label as downstream financial proof.

# Errors

ReviewEvidenceMissing.

# Serialization

Keep original employment/Payroll decision stages separate.

# Testing

**Proposed; NotRun.** Test appointment without review/owner receipts; no verified review or posted result.
