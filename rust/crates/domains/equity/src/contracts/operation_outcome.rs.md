<!-- Resolve issued shares by original operation; planned design only, no implementation claimed. -->

# Ownership

This file owns durable outcome lookup contract for equity operation.

# Does not own

This file does not own owner execution or new admission.

# Invariants

Same scoped operation plus semantic digest maps to previous result or explicit unknown

# Integration

~~~text
Register commit owner
   ↓
Resolve issued shares by original operation
   ↓
Equity clients
~~~

# Scalability

Index Book, issuer and OpId; bound history queries

# Determinism

Do not infer failure from timeout

# Resource safety

No second issuance while original outcome unknown

# Errors

OperationDigestConflict or OutcomeUnknown

# Serialization

Original OpId, scope and receipt

# Testing

**Proposed; NotRun.** Lost response after issue 60 does not allow another 60.
