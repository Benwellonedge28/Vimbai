<!-- Effective exit vs future notice; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify observed actionable exit date independently of acknowledgment.

# Does not own

This file does not own revoking access or executing final pay.

# Invariants

Future confirmed notice is not completed exit and no actions qualify from acknowledgement.

# Integration

~~~text
Original notice and qualified exit evidence
   ↓
Effective exit vs future notice
   ↓
Offboarding review
~~~

# Scalability

Resolve active cases per worker scope.

# Determinism

Keep effective date and recorded date separate.

# Resource safety

Future and provisional states not active revocation.

# Errors

ExitNotEffective.

# Serialization

Serialize planned/actual date roles with source refs.

# Testing

**Proposed; NotRun.** Before effective exit, account and pay state untouched.
