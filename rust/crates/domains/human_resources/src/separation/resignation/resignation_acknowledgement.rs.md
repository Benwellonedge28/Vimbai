<!-- Future resignation acknowledgment; planned design only, no implementation claimed. -->

# Ownership

This file owns record notice receipt without ending job.

# Does not own

This file does not own revoking access or final pay.

# Invariants

Future resignation acknowledgment is not actual exit, revocation or settlement.

# Integration

~~~text
Scoped notice revision and effective exit proposal
   ↓
Future resignation acknowledgment
   ↓
Separation workflow
~~~

# Scalability

Read pending notices at fixed cut.

# Determinism

Keep notice/acknowledgment dates distinct from effective exit.

# Resource safety

No downstream effects on acknowledgment.

# Errors

ExitNotEffective and ReceiptMissing.

# Serialization

Persist acknowledgment and pending exit independently.

# Testing

**Proposed; NotRun.** Future acknowledgment leaves payroll and access unchanged.
