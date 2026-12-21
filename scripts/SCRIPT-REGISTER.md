# Ownership

This file owns the proposed inventory contract that distinguishes existing script entry points from planned orchestration paths. Proposed owner-local design at `scripts/SCRIPT-REGISTER.md`, derived from `scripts/SCRIPTS-DESIGN.md:597` and the existing master lifecycle and non-duplication rules.

# Does not own

This file does not own shipping status, release qualification, tool execution or replacement of the source tree.

# Invariants

At merged baseline f92f21c, existing script entry points are backup_neo4j.sh, deploy.sh, make_offline_bundle.sh, preflight.sh and restore_neo4j.sh. Paths listed only in a master design are planned, not present or approved; duplicate aliases reference the canonical path.

# Integration

```text
pinned tree and master inventory
    ↓
script register
    ↓
orchestration design reviewer
```

# Scalability

No semantic limit is imposed on registered entry points and revisions. Configurable resource budgets may defer processing but cannot change qualification or hide unresolved work.

# Determinism

Pin the tree and inventory revision; sort exact repository-relative paths and preserve legacy path mappings.

# Resource safety

Enumerate metadata by bounded pages; reject traversal and avoid reading credentials or private outputs.

# Errors

Absent source, planned-only, duplicate alias and unverified owner are explicit statuses.

# Serialization

A versioned descriptor includes `path, baseline_commit, master_anchor, role, implementation_state, companion_ref, provenance_ref`; preserve exact typed scope and stable references, distinguish absent, unknown and terminal status.

# Testing

Proposed acceptance (NotRun): NotRun fixture: a planned bin utility is absent from pinned tree; it is reported Planned rather than Present, even with a design companion. No live operation or implementation verification has been performed.
