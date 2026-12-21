<!-- Physical asset retirement state; planned design only, no implementation claimed. -->

# Ownership

This file owns recording a separately evidenced lifecycle retirement.

# Does not own

This file does not own determining sale settlement or recognizing derecognition.

# Invariants

Retired state is based on owner physical evidence and does not imply any cash receipt or recognized ledger result.

# Integration

~~~text
Qualified physical retirement evidence
   ↓
Physical asset retirement state
   ↓
Register and disposal review
~~~

# Scalability

Page scoped lifecycle changes.

# Determinism

Freeze reason, effective date and original operation identity.

# Resource safety

Do not trigger other owners’ effects on state projection.

# Errors

MissingRetirementEvidence and ConflictingOperation differ.

# Serialization

Store physical state and refs distinctly from financial states.

# Testing

**Proposed; NotRun.** A retired asset with USD300 quote but no receipt or decision stays retired with unconfirmed financial treatment.
