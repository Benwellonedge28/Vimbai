# Ownership

This file owns the content integrity proposed synthetic test contract for Sync Server (documents). Test exact opaque content identity preservation without prescribing cryptographic implementation.

Master: `SYNC-SERVER-DESIGN.md` line 3384; planned path `rust/apps/sync-server/tests/documents/content_integrity.rs`. Design/evidence specification only, not implementation or executed acceptance.

# Does not own

This file does not own runtime deployment, actual networking, cryptographic or authentication mechanisms, credential processing, permission decisions, financial interpretation, journal mutation, replica conflict resolution or durable data mutation. The corresponding canonical owners supply opaque evidence references; the host must not create authority.

# Invariants

- Test exact opaque content identity preservation without prescribing cryptographic implementation.
- Keep original operation identity, opaque owner evidence reference, scoped edition, and disposition explicit when relevant. Accepted, durable replica completion and verified posting are separate.
- Treat missing evidence as incomplete or unknown; never infer valid completion from transport arrival, elapsed time or a successful unrelated request.

# Integration

```text
Synthetic fixture and supplied authoritative owner result
    ↓
content integrity (proposed synthetic test contract)
    ↓
Verification evidence register
```

Inputs carry fixture/candidate revision, declared scope, operation or evidence identity and status. Output is the content integrity result or architectural finding with the owner evidence preserved unchanged.

# Scalability

No semantic limit is imposed on the number of content integrity evidence records. Handle incremental batches and independent scopes under explicit resource budgets. Work interrupted by a budget remains incomplete and reports the remaining scope.

# Determinism

Pin candidate and owner-reference revision. Order fixture and result records by stable identity, scope and declared order rather than observation arrival. Test exact opaque content identity preservation without prescribing cryptographic implementation. Identical inputs and reference versions must produce equivalent disposition; duration/memory measurements are observations, not reproducible constants.

# Resource safety

Safe Rust only for future implementation. This document specifies inert, synthetic records and host result semantics. Bound work buffers, clean up fixture-owned resources and disclose incomplete scope on cancellation. Do not include real private data, operational secrets or external account/network actions.

# Errors

Report unavailable owner evidence, incompatible scope/version, interrupted processing, mismatched expected vs observed disposition and unsupported result status distinctly. Do not replace unresolved outcome with presumed failure or success. Include a sanitized fixture/record identifier and evidence disposition, not private content.

# Serialization

Use versioned evidence metadata with original opaque payload/reference unchanged. Preserve fixture/candidate identity, scope, expected result, observed disposition and exact evidence edition. Keep missing, unsupported, NotRun and executed results distinct; no coercion of exact numerical payloads.

# Testing

Proposed fixture SS138-2435 (NotRun): Two mock content references differ, owner labels mismatch; host preserves mismatch. Assert the stated invariant, not an inferred successful result. Check replay of identical fixture identities does not invent additional owner effects; a missing owner reference leaves evidence incomplete. No live endpoint, real credential, actual authority decision or execution evidence is supplied by this document.
