<!-- Applicability; planned design only, no implementation claimed. -->

# Ownership

This file owns the proposed `methodologies::applicability` contract within Projects: Evaluate project scope and prerequisites before selecting a profile; fail unresolved when rules overlap without precedence. The planned target `src/methodologies/applicability.rs` is declared in its pinned owner design, line 2058.

# Does not own

This file does not own external regulatory or contractual decisions, payments, accounting recognition, ledger posting, user permissions, or physical assets. Cite an independently verified owner decision rather than manufacturing it in Projects.

# Invariants

Evaluate project scope and prerequisites before selecting a profile; fail unresolved when rules overlap without precedence. For this family, all methods use shared project authorities and preserve historical edition bindings. Preserve the legacy design and source paths; this companion specifies a future implementation contract only.

# Integration

~~~text
governing approval and selected methodology edition
   ↓
Applicability
   ↓
shared Projects lifecycle and metrics
~~~

# Scalability

No semantic limit is imposed on eligible scoped records. Evaluate applicable editions through scoped lookup and paginate evidence links; processing exhaustion is pending, not implicit approval.

# Determinism

Select matching immutable scoped source editions before calculation, comparison or decision. Use explicit valid-time rules and stable source-ID tie-breaks.

# Resource safety

Use safe Rust. Keep restricted payloads owned by the source; publish the minimum scoped references and avoid exposing private identifiers through errors or telemetry.

# Errors

Use stable typed states including UnsupportedProfile / ConflictingDependencies. Missing, invalid, withheld and conflicting inputs are distinct; do not coerce them into success or zero.

# Serialization

Use additive schema evolution with explicit edition and these fields as applicable: profile_id, profile_revision, effective_scope, required_gates. Preserve units and currency on numeric values. Reject unsupported state-changing semantics before creating an effect.

# Testing

**Proposed; NotRun.** Original suite case: One accepted item is mapped into a predictive phase and an agile iteration. Report it once in consolidated performance, retain both links and require the governing approval before closing the phase. Isolate this module with one fixture that satisfies its rule and one changing only the governed fact. Require this module-specific result: Evaluate project scope and prerequisites before selecting a profile; fail unresolved when rules overlap without precedence.
