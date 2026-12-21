# Ownership

This file owns the script-level compatibility descriptor for legacy CLI names, input contract versions and tool capabilities. Proposed owner-local design at `scripts/COMPATIBILITY.md`, derived from `scripts/SCRIPTS-DESIGN.md:599` and the existing master lifecycle and non-duplication rules.

# Does not own

This file does not own supported platform declarations not established by the owner, deployment policy, or execution of commands.

# Invariants

Existing script names and observed interface behavior remain identifiable. A new interface cannot silently repurpose a legacy flag or default; unsupported tool/profile versions are reported explicitly rather than guessed.

# Integration

```text
pinned entry-point inventory and owner tool capability descriptors
    ↓
script compatibility model
    ↓
script interface reviewer
```

# Scalability

No semantic limit is imposed on compatibility records or version mappings. Configurable resource budgets may defer processing but cannot change qualification or hide unresolved work.

# Determinism

Choose mapping by exact legacy signature, profile and pinned capability edition; never by ambient environment ordering.

# Resource safety

Compare descriptors in bounded read-only batches; do not log secrets, execute external tools or change profiles in review.

# Errors

Ambiguous alias, missing capability version and unsupported behavior are distinct.

# Serialization

A versioned descriptor includes `legacy_path, legacy_signature_ref, proposed_interface_ref, tool_capability_ref, mapping_status`; preserve exact typed scope and stable references, distinguish absent, unknown and terminal status.

# Testing

Proposed acceptance (NotRun): Synthetic old flag and proposed flag share a name but differ in meaning; mark incompatible until an explicit mapping is reviewed. No live operation or implementation verification has been performed.
