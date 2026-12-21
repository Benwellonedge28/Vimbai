# Ownership

This file owns the dependency-ordered documentary work package register for the local-runtime application, in the exact master-design location `docs/IMPLEMENTATION_PLAN.md`. It documents interface boundaries and status evidence, not a new source module. Its review record identifies work_package_ref, predecessor_refs, completion_evidence_refs. This application owns on-device composition and lifecycle presentation; shared reusable execution and public API semantics remain with their existing owners.

Design basis: `rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:2705` (explicit documentation tree), section 108 at line 3232 (Implementation sequence), pinned preview `ad1ab92eba34d692aa4ab992876ee5d7a72c7b52`. The master is the requirement source, and this file is a scoped documentary supplement; it does not replace the master or claim its planned work has executed.

# Does not own

This file does not own runtime scheduling, credentials, authorisation decisions, financial processing, data transfer, operating-system procedures, or active deployment. It does not duplicate authoritative API, Runtime, Common, Ledger Core, Ledger Services, security, identity, or domain contracts. It records references to separately owned artifacts, never their private contents.

# Invariants

- A planned task is never credited as implemented solely from documentation.
- Separation between declared, planned, available, assessed, and demonstrated behavior is mandatory; no missing assessment becomes a pass.
- Existing behavior is attributed to the source revision that evidenced it; proposed design and future implementation are separately identified.

# Integration

```text
master and owner-supplied documentary evidence references
    ↓
docs/IMPLEMENTATION_PLAN.md
    ↓
local-runtime architecture / compatibility / release reviewer
```

The consumer compares declared references and applicability at the same revision, not mutable runtime state. A conflict or unsupported dependency remains explicit. No instruction in this document initiates or authorises operations.

# Scalability

No semantic limit is imposed on the number of dependency-ordered documentary work package register entries. Preserve revision and scope for each evidence record, use incremental review and explicit incomplete coverage instead of silently truncating the inventory.

# Determinism

Identical pins, owner references, version and scope yield the same documentary findings. Order independent records by stable identifier; preserve explicit predecessor order where meaningful. Time, release or environment assumptions must be supplied as references, not inferred from ambient defaults.

# Resource safety

Future implementation remains Safe Rust with owner-assigned resource budgets; a documentary review must not spawn or modify runtime components, parse sensitive record bodies, touch protected storage, or perform network operations. Cancellation or incomplete review leaves evidence status unresolved.

# Errors

Missing reference, unsupported version, incompatible scope, ambiguous mapping, absent verification and divergent owner requirements are distinct findings. Preserve the offending reference and report a blocked or not-run state as appropriate rather than inferring success.

# Serialization

Evidence register fields (work_package_ref, predecessor_refs, completion_evidence_refs) carry canonical opaque identifiers, format revision, scope and explicit null/absence distinctions. Record references only; do not embed credentials, protected data or executable configuration. Unknown mandatory semantics remain unsupported.

# Testing

Proposed synthetic documentary fixture — A complete specification for P1, no source evidence; P1 remains designed only.

Verify the stated invariant against swapped artifact versions, absent mandatory evidence and unchanged repeat inputs. Compare expected distinctions in the documentary output; no actual runtime action or test execution is implied. Acceptance: NotRun.
