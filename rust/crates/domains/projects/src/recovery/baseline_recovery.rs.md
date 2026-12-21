<!-- Verify restored baseline pointer; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify restored active baseline reference.

# Does not own

This file does not own activating a writer.

# Invariants

Wrong approved pointer keeps writes blocked even when archive bytes verify.

# Integration

~~~text
Staged snapshot and baseline receipt
   ↓
Verify restored baseline pointer
   ↓
Restore gate
~~~

# Scalability

Check exact pointer per scope.

# Determinism

Pin archive cut and accepted revision.

# Resource safety

Do not activate until qualified repair.

# Errors

PointerMismatch.

# Serialization

Store old and expected pointer IDs.

# Testing

**Proposed; NotRun.** Restore valid bytes with wrong pointer; writes blocked.
