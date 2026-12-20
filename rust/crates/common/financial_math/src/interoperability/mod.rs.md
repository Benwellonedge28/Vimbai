<!-- Src Interoperability module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named interoperability module interfaces, including `canonical_schema.rs`, `decimal_serialisation.rs`, `rate_serialisation.rs`, `schedule_serialisation.rs`, `schema_version.rs`, `standards_reference.rs`. The pinned owner design declares `src/interoperability/mod.rs` at line 928.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Compose these declared sibling contracts without introducing operational or financial effects: `calculation_exchange`, `canonical_schema`, `decimal_serialisation`, `rate_serialisation`, `schedule_serialisation`, `schema_version`, `standards_reference`. Resolve individual prerequisite evidence before qualified interpretation. Preserve pure typed inputs, scope, method and precision. Calculation results are not business authorization, settled outcomes, recognized values or posting evidence. Expose each previously verified child interface only in its declared role: `canonical_schema.rs`, `decimal_serialisation.rs`, `rate_serialisation.rs`, `schedule_serialisation.rs`, `schema_version.rs`, `standards_reference.rs`. Importing the group dispatches no work.

# Integration

~~~text
Approved numeric schema and qualified value
   ↓
Src Interoperability module boundary
   ↓
Typed numerical interchange
~~~

# Scalability

No semantic limit is imposed on valid interoperability records. Use bounded policy-driven pages or continuation with explicit coverage; no fabricated complete result.

# Determinism

Pin method and input version, scope and temporal basis. Order by pinned original schema, method/version and stable case sequence. Ingestion timing and consumer implementation cannot reinterpret a historical record.

# Resource safety

Use safe Rust. Isolate fixture and migration execution and preserve old wire format in compatibility only.

# Errors

Use typed UnsupportedSchema / PrecisionLoss / QualificationMissing / NotRun outcomes. Preserve original inputs and report error or qualified approximate results separately.

# Serialization

Version boundary fields `schema_rev`, `method_rev`, `unit`, `value`, `precision`. Store exact quantities with units/currency, explicit precision and scoped IDs; missing, null, unauthorized, invalid and qualified zero are not synonyms.

# Testing

**Proposed; NotRun.** Legacy compatibility and independently measured performance (NotRun). Retain Treasury's existing monthly conventional basis and decimal/API behaviors. Qualified generalized schedules require stated frequency and source coverage rather than monthly default. Verify exact serialization and typed undefined versus zero, and compare deterministic concurrent and streamed results with isolated reference fixtures before measuring execution costs. An unrun scenario receives NotRun. In a synthetic composition fixture, import each previously qualified child (`canonical_schema.rs`, `decimal_serialisation.rs`, `rate_serialisation.rs`, `schedule_serialisation.rs`, `schema_version.rs`, `standards_reference.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
