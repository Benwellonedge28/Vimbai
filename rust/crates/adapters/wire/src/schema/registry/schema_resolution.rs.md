<!-- Required version resolution before dispatch; planned design only, no implementation claimed. -->

# Ownership

This file owns compatible envelope schema and negotiation result.

# Does not own

This file does not own guessing unknown fields or exercising business intent.

# Invariants

Bind namespace, schema edition, required features and direction of compatible migration. Unsupported required edition/field stops before owner dispatch; optional known extensions remain supported only according to the approved contract.

# Integration

~~~text
Versioned envelope and registry edition
   ↓
Required version resolution before dispatch
   ↓
Wire validation and consumer adapter
~~~

# Scalability

Use indexed resolution and bounded schema validation.

# Determinism

Pin version and negotiated direction.

# Resource safety

Typed denial before any external effect.

# Errors

UnsupportedRequiredSchema, RequiredFieldUnknown, RegistryChanged.

# Serialization

Namespace/schema ID, edition, required features and admitted negotiation.

# Testing

**Proposed; NotRun.** Required edition unsupported gives typed refusal with zero consumer calls.
