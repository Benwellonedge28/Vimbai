# Ownership

This file owns the local and connected response contract comparison for the local-runtime application, in the exact master-design location `docs/compatibility/API_PARITY.md`. It documents interface boundaries and status evidence, not a new source module. Its review record identifies operation_ref, local_result_ref, connected_result_ref, qualification. This application owns on-device composition and lifecycle presentation; shared reusable execution and public API semantics remain with their existing owners.

Design basis: `rust/apps/local-runtime/LOCAL-RUNTIME-DESIGN.md:2808` (explicit documentation tree), section 69 at line 1948 (Local and connected execution parity), pinned preview `ad1ab92eba34d692aa4ab992876ee5d7a72c7b52`. The master is the requirement source, and this file is a scoped documentary supplement; it does not replace the master or claim its planned work has executed.

# Does not own

This file does not own runtime scheduling, credentials, authorisation decisions, financial processing, data transfer, operating-system procedures, or active deployment. It does not duplicate authoritative API, Runtime, Common, Ledger Core, Ledger Services, security, identity, or domain contracts. It records references to separately owned artifacts, never their private contents.

# Invariants

- Same result label alone does not prove identical financial semantics.
- Separation between declared, planned, available, assessed, and demonstrated behavior is mandatory; no missing assessment becomes a pass.
- Existing behavior is attributed to the source revision that evidenced it; proposed design and future implementation are separately identified.

# Integration

```text
master and owner-supplied documentary evidence references
    ↓
docs/compatibility/API_PARITY.md
    ↓
local-runtime architecture / compatibility / release reviewer
```

The consumer compares declared references and applicability at the same revision, not mutable runtime state. A conflict or unsupported dependency remains explicit. No instruction in this document initiates or authorises operations.

# Scalability

No semantic limit is imposed on the number of local and connected response contract comparison entries. Preserve revision and scope for each evidence record, use incremental review and explicit incomplete coverage instead of silently truncating the inventory.

# Determinism

Identical pins, owner references, version and scope yield the same documentary findings. Order independent records by stable identifier; preserve explicit predecessor order where meaningful. Time, release or environment assumptions must be supplied as references, not inferred from ambient defaults.

# Resource safety

Future implementation remains Safe Rust with owner-assigned resource budgets; a documentary review must not spawn or modify runtime components, parse sensitive record bodies, touch protected storage, or perform network operations. Cancellation or incomplete review leaves evidence status unresolved.

# Errors

Missing reference, unsupported version, incompatible scope, ambiguous mapping, absent verification and divergent owner requirements are distinct findings. Preserve the offending reference and report a blocked or not-run state as appropriate rather than inferring success.

# Serialization

Evidence register fields (operation_ref, local_result_ref, connected_result_ref, qualification) carry canonical opaque identifiers, format revision, scope and explicit null/absence distinctions. Record references only; do not embed credentials, protected data or executable configuration. Unknown mandatory semantics remain unsupported.

# Testing

Proposed synthetic documentary fixture — Local provisional and connected committed responses differ despite equal amount.

Verify the stated invariant against swapped artifact versions, absent mandatory evidence and unchanged repeat inputs. Compare expected distinctions in the documentary output; no actual runtime action or test execution is implied. Acceptance: NotRun.
