# Ownership

This file owns the cross-component interface integration contract for qualified calculation-request edition versus actual business result. Exact master placement `rust/crates/application/automation-hands/docs/integration/application/CALCULATION_SURFACE_BINDING.md` is listed in `rust/crates/application/automation-hands/AUTOMATION-HANDS-DESIGN.md` line 3416. Application and Calculations supplies independently authoritative records/evidence. Hands owns the association of documentary intent/outcome references across the owner boundary. It specifies cross-owner consistency, not a duplicate action leaf or another owner service.

# Does not own

Hands does not own or implement actual business operations, document contents, live external communications, device controls, legal determinations, authorization, payments or ledger posting. The action-specific contracts remain owners of individual intent and outcome references. This integration contract does not authorize protected acts, dispatch commands or determine the underlying owner's result.

# Invariants

- Cross-owner qualification case: Calculation returns a valid numerical result but no application acceptance evidence. Required outcome: Calculation result separate from business effect.
- The original occurrence and operation identity, action/contract edition, Book/scope, document or source revision and dependency records must be independently attributable. Approval evidence retains issuing owner, scope, recorded status and version, without being equated to any business effect.
- The receiving owner/result references keep result category and original identity distinct from acknowledgement. Unknown after handoff remains unknown under the original operation; repeated identity cannot imply a second effect, and changed source revision is contradictory.
- Cross-owner consistency is evaluated at the cited evidence boundary, not inferred from a generated artifact, numerical agreement, display label or nearby source status.

# Integration

```text
Automation Hands original intent + source/document edition references
    ↓
integration/application/CALCULATION_SURFACE_BINDING.md
    ↓
Application and Calculations independently reported result and receipt references
```

This specific handoff carries descriptive typed context and references between existing owner contracts. No executable interface, call sequence, raw document extraction, actual external action or grant is specified.

# Scalability

No semantic limit is imposed on independently identified cross-owner records for qualified calculation-request edition versus actual business result. Preserve bounded work/page coverage, return explicit incomplete scope, and avoid silently dropping unmatched documentary references.

# Determinism

Match exact request identities, owner-scoped references, source/document editions and recorded result stages. Same source evidence produces the same documentary disposition; historical references do not change because newer editions become available.

# Resource safety

Use safe Rust, bounded synthetic fixtures, canonical Common units and exact Money where relevant. Reference-only data must never require live external access, personal document contents, credential material, protected actions, industrial procedures, or observing actual financial transactions.

# Errors

Distinct missing dependency, unsupported source edition, inconsistent scope, conflicting replay, unknown owner result and explicit failure states remain visible. An unavailable receipt cannot be treated as accepted, committed, delivered, legally valid or rolled back.

# Serialization

Preserve opaque original operation/occurrence identity, source/document revision, owner/evidence reference kind, scope, result stage, declared unit or currency and precision where present, authority evidence version and explicit unresolved state. Reuse approved owner wire representations; no competing schema or confidential field values.

# Testing

Proposed EXT141-3171 (NotRun). Synthetic cross-owner fixture: Calculation returns a valid numerical result but no application acceptance evidence. Expected: Calculation result separate from business effect. Assert exact request-origin, source edition, scoped owner evidence references and result stage; duplicate/reordered observations cannot strengthen qualification. No implementation or live owner interaction was executed.
