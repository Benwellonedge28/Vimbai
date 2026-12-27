# conversion/contextual/context_validation.rs

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page: it would hold nothing of its own. See `conversion/contextual/context.rs`.

<!-- Scoped conversion context validation; planned design only, no implementation claimed. -->

# Ownership

This file owns checking explicit contextual parameter coverage before numeric conversion.

# Does not own

This file does not own defining physical quantities or substituting implicit configuration.

# Invariants

Units alone cannot resolve variable package, density or calendar basis; required missing context stays typed.

# Integration

~~~text
Context schema and exact requested conversion
   ↓
Scoped conversion context validation
   ↓
Conversion admission
~~~

# Scalability

Inspect bounded required parameter set per scope.

# Determinism

Freeze context schema and observed source revision.

# Resource safety

Do not use metadata or latest lookup when required evidence is absent.

# Errors

ContextMissing, ConflictingContext and ScopeMismatch differ.

# Serialization

Store typed parameter presence and owner references.

# Testing

**Proposed; NotRun.** A variable carton with no qualified batch evidence does not convert.
