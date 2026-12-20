<!-- Payroll handoff authority boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify HR source scope and independent Payroll evidence for readiness.

# Does not own

This file does not own creating runs or getting person paid.

# Invariants

An HR appointment alone provides no Payroll approval, run or ledger receipt.

# Integration

~~~text
Authoritative HR state plus independent payroll input scope decision
   ↓
Payroll handoff authority boundary
   ↓
Payroll coordination
~~~

# Scalability

Page qualified workers per authorized run cut.

# Determinism

Use exact worker ID and effective employment term.

# Resource safety

No effects from appointment status alias.

# Errors

PayrollInputUnverified, ScopeMismatch.

# Serialization

Serialize gate results and original source IDs.

# Testing

**Proposed; NotRun.** Synthetic appointment alone creates no pay line.
