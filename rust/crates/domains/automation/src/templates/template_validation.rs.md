<!-- Inert review template validation; planned design only, no implementation claimed. -->

# Ownership

This file owns validate approved internal template shape and registration.

# Does not own

This file does not own executing template content.

# Invariants

Approved template creates planned disabled task until exact revision authority; unsupported content stays inert.

# Integration

~~~text
Scoped template definition and registry
   ↓
Inert review template validation
   ↓
Review task creation
~~~

# Scalability

Validate bounded typed fields.

# Determinism

Freeze exact template revision.

# Resource safety

Reject unknown executable shapes before running.

# Errors

UnsupportedTemplate, ApprovalMissing.

# Serialization

Record original template and qualification state.

# Testing

**Proposed; NotRun.** Unregistered payload yields no enabled task.
