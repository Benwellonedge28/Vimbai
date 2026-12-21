<!-- Qualified review configuration; planned design only, no implementation claimed. -->

# Ownership

This file owns validate inert configured template before proposed scheduling.

# Does not own

This file does not own activating unregistered payloads.

# Invariants

Registered review template still stays disabled until valid scope, approval and exact configuration revision.

# Integration

~~~text
Template configuration and current grant
   ↓
Qualified review configuration
   ↓
Scheduling proposal
~~~

# Scalability

Verify bounded typed configuration keys.

# Determinism

Pin schema revision and owner requirement.

# Resource safety

No interpretation as executable content.

# Errors

UnsupportedConfiguration, MissingApproval.

# Serialization

Preserve safe configuration hash and validation status.

# Testing

**Proposed; NotRun.** Invalid entry refuses and exact approved disabled task remains untouched.
