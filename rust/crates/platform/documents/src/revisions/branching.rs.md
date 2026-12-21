<!-- Draft branch identity; planned design only, no implementation claimed. -->

# Ownership

This file owns branch scope and expected parent binding.

# Does not own

This file does not own issuing documents or assigning legal numbers.

# Invariants

Joining one branch to a proposed issuance does not apply another branch or qualify a second issuance under the same intent.

# Integration

~~~text
Draft creator and expected head
   ↓
Draft branch identity
   ↓
Lifecycle coordinator
~~~

# Scalability

Page active branches for one document.

# Determinism

Bind branch and parent by stable scope and expected version.

# Resource safety

Do not keep a write lock during rendering.

# Errors

StaleHead differs from OutcomeUnknown.

# Serialization

Store branch ID, parent, edition and operation.

# Testing

**Proposed; NotRun.** Two drafts from R1 cannot both satisfy one issuance intent.
