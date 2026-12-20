<!-- Verify returned costing evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Read and validate Costing outcome ownership and revision.

# Does not own

This file does not own Costing authority or committed adjustment.

# Invariants

A returned component id does not prove whole allocation complete

# Integration

~~~text
Costing durable outcome
   ↓
Verify returned costing evidence
   ↓
Trade read model
~~~

# Scalability

Read exact operation at named cut

# Determinism

Match request and output digest

# Resource safety

Never overwrite older result on reply mismatch

# Errors

Unknown and complete remain distinct

# Serialization

Owner result ref and input digest

# Testing

**Proposed; NotRun.** Valid superseded output does not qualify revised request
