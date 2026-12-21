# Ownership

This file owns the documentary lifecycle and evidence states shared by script orchestrators. Proposed owner-local design at `scripts/EXECUTION-MODEL.md`, derived from `scripts/SCRIPTS-DESIGN.md:598` and the existing master lifecycle and non-duplication rules.

# Does not own

This file does not own authority grants, target mutation, recovery recipes, domain-specific validation or live tool execution.

# Invariants

Resolve, validate, plan, authorize, prepare, execute, verify, finalize and clean up are distinct lifecycle phases. An uncertain execution handoff must retain its original identity; finalization requires independently evidenced postconditions, not just a final process exit.

# Integration

```text
scoped invocation and owner outcome references
    ↓
script execution lifecycle model
    ↓
diagnostic/verification result reader
```

# Scalability

No semantic limit is imposed on invocations or lifecycle observations. Configurable resource budgets may defer processing but cannot change qualification or hide unresolved work.

# Determinism

Pin operation identity and ordered lifecycle observations; repeated terminal evidence resolves the same invocation, not a new event.

# Resource safety

Model temporary resource ownership and explicitly outstanding recovery evidence; interruption retains required evidence.

# Errors

Classify rejected pre-handoff, unknown post-handoff, failed verification and qualified completion separately.

# Serialization

A versioned descriptor includes `invocation_ref, phase, phase_observation_ref, owner_outcome_ref, verified_postcondition_ref, recovery_evidence_ref`; preserve exact typed scope and stable references, distinguish absent, unknown and terminal status.

# Testing

Proposed acceptance (NotRun): Synthetic S2 interruption after owner handoff and before verification must remain Unknown, not trigger another operation or claim success. No live operation or implementation verification has been performed.
