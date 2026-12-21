# Ownership

This file owns the interface contract for thin orchestration entry points, not for the authoritative tools they invoke. Proposed owner-local design at `scripts/SCRIPTS-CONTRACT.md`, derived from `scripts/SCRIPTS-DESIGN.md:595` and the existing master lifecycle and non-duplication rules.

# Does not own

This file does not own ledger, database, deployment, security, or reconciliation algorithms; the invoked owner remains authoritative.

# Invariants

Resolve the target and requested postcondition before invoking an authoritative tool. A final command exit code is insufficient to claim completion; preserve uncertainty after an interrupted handoff.

# Integration

```text
operator-declared operation and target profile
    ↓
script entry-point contract
    ↓
authoritative tool and independent result reader
```

# Scalability

No semantic limit is imposed on script invocation identities. Configurable resource budgets may defer processing but cannot change qualification or hide unresolved work.

# Determinism

Normalize selected profile and command definition version before producing the execution intent; preserve exact arguments and results.

# Resource safety

Acquire no more resources than the declared invocation budget; temporary artifacts may be dropped only when no recovery evidence depends on them.

# Errors

Distinguish invalid intent, target mismatch, missing prereq, interrupted outcome and failed postcondition.

# Serialization

A versioned descriptor includes `execution_intent_ref, target_profile_ref, tool_version_ref, original_invocation_ref, outcome_ref and postcondition_evidence_ref`; preserve exact typed scope and stable references, distinguish absent, unknown and terminal status.

# Testing

Proposed acceptance (NotRun): Synthetic fixture S1 has a final command exit 0 but missing required postcondition evidence; qualification remains incomplete. No live operation or implementation verification has been performed.
