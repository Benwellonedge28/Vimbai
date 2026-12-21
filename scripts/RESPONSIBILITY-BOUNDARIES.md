# Ownership

This file owns the mapping of script orchestration responsibilities to the component that owns the operation. Proposed owner-local design at `scripts/RESPONSIBILITY-BOUNDARIES.md`, derived from `scripts/SCRIPTS-DESIGN.md:596` and the existing master lifecycle and non-duplication rules.

# Does not own

This file does not own authoritative calculation, validation, policy, data mutation or execution logic; no duplicate implementations.

# Invariants

Backup/restore delegates data interpretation to the database owner; deployment delegates catalogue and deployment validation to the owning tools; financial reconciliation delegates ledger authority. A script-level observation never replaces an owner outcome.

# Integration

```text
script purpose and declared effect class
    ↓
script responsibility boundary map
    ↓
owning component or XTASK
```

# Scalability

No semantic limit is imposed on owner-scoped orchestration descriptors. Configurable resource budgets may defer processing but cannot change qualification or hide unresolved work.

# Determinism

Stable owner identity and operation class select the same boundary independently of shell or profile; ambiguous owner stays unresolved.

# Resource safety

Reference owner capabilities without copying protected data or invoking other owners from review.

# Errors

Unknown owner, ambiguous overlap, incompatible contract and unsupported profile remain explicit.

# Serialization

A versioned descriptor includes `script_path, purpose, effect_class, owner_ref, owner_contract_version, boundary_status`; preserve exact typed scope and stable references, distinguish absent, unknown and terminal status.

# Testing

Proposed acceptance (NotRun): Synthetic backup wrapper receives an observed balance mismatch; wrapper cannot recalculate the authoritative amount or replace an owner result. No live operation or implementation verification has been performed.
