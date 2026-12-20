<!-- Bind movement to originating register effect; planned design only, no implementation claimed. -->

# Ownership

This file owns signed units and immutable source operation.

# Does not own

This file does not own settlement or payment movement.

# Invariants

Only qualified class-scoped receipt contributes to confirmed issued quantity

# Integration

~~~text
Confirmed register effect
   ↓
Bind movement to originating register effect
   ↓
Movement read model
~~~

# Scalability

Maintain stable sequence and point snapshots

# Determinism

Apply once per original OpId/digest

# Resource safety

No downstream cash confirmation from movement alone

# Errors

MovementEvidenceMissing

# Serialization

MovementId, units, owner receipt and cut

# Testing

**Proposed; NotRun.** Replay 60-unit issuance shows same movement and unissued 40.
