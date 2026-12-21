<!-- Resume after replacement; planned design only, no implementation claimed. -->

# Ownership

This file owns validate current epoch and scoped recovery authority.

# Does not own

This file does not own reviving retired worker grants.

# Invariants

Stale epoch and revoked offline grant cannot resume action; current worker retains last verified checkpoint.

# Integration

~~~text
Current worker epoch and checkpoint
   ↓
Resume after replacement
   ↓
Recovery gate
~~~

# Scalability

Validate independent workflow assignments by scope.

# Determinism

Pin original identity and current owner proof.

# Resource safety

Deny protected state if scope no longer authorized.

# Errors

FencedWriter, ResumeRevoked.

# Serialization

Capture safe reason, verified checkpoint and epoch ref.

# Testing

**Proposed; NotRun.** Old worker cannot change checkpoint; original owner recovery on new epoch only.
