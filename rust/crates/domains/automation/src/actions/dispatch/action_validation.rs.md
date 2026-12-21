<!-- Validate inert task admission; planned design only, no implementation claimed. -->

# Ownership

This file owns screen registered internal administrative actions before qualification.

# Does not own

This file does not own loading executable payloads or connecting externally.

# Invariants

Unregistered payload refused and exact approved template remains disabled until current authorization.

# Integration

~~~text
Typed action descriptor and live authority
   ↓
Validate inert task admission
   ↓
Scheduler admission
~~~

# Scalability

Validate bounded inner fields.

# Determinism

Freeze adapter/schema edition for match.

# Resource safety

Never execute unsupported input.

# Errors

UnsupportedAction, ScopeDenied.

# Serialization

Serialize descriptor reference and safe refusal only.

# Testing

**Proposed; NotRun.** Reject unsupported content and confirm no downstream effects.
