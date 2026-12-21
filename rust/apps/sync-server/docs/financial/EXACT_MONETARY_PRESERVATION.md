# Ownership

This file owns the exact monetary preservation design boundary contract for Sync Server (financial). Host preserves exact owner-encoded values and unit/currency identities without rounding or inference.

Master: `SYNC-SERVER-DESIGN.md` line 3109; planned path `rust/apps/sync-server/docs/financial/EXACT_MONETARY_PRESERVATION.md`. Design/evidence specification only, not implementation or executed acceptance.

# Does not own

This file does not own runtime deployment, actual networking, cryptographic or authentication mechanisms, credential processing, permission decisions, financial interpretation, journal mutation, replica conflict resolution or durable data mutation. The corresponding canonical owners supply opaque evidence references; the host must not create authority.

# Invariants

- Host preserves exact owner-encoded values and unit/currency identities without rounding or inference.
- Keep original operation identity, opaque owner evidence reference, scoped edition, and disposition explicit when relevant. Accepted, durable replica completion and verified posting are separate.
- Treat missing evidence as incomplete or unknown; never infer valid completion from transport arrival, elapsed time or a successful unrelated request.

# Integration

```text
Versioned host description and authoritative owner evidence
    ↓
exact monetary preservation (design boundary contract)
    ↓
Hosting composition and review
```

Inputs carry fixture/candidate revision, declared scope, operation or evidence identity and status. Output is the exact monetary preservation result or architectural finding with the owner evidence preserved unchanged.

# Scalability

No semantic limit is imposed on the number of exact monetary preservation evidence records. Handle incremental batches and independent scopes under explicit resource budgets. Work interrupted by a budget remains incomplete and reports the remaining scope.

# Determinism

Pin candidate and owner-reference revision. Order fixture and result records by stable identity, scope and declared order rather than observation arrival. Host preserves exact owner-encoded values and unit/currency identities without rounding or inference. Identical inputs and reference versions must produce equivalent disposition; duration/memory measurements are observations, not reproducible constants.

# Resource safety

Safe Rust only for future implementation. This document specifies inert, synthetic records and host result semantics. Bound work buffers, clean up fixture-owned resources and disclose incomplete scope on cancellation. Do not include real private data, operational secrets or external account/network actions.

# Errors

Report unavailable owner evidence, incompatible scope/version, interrupted processing, mismatched expected vs observed disposition and unsupported result status distinctly. Do not replace unresolved outcome with presumed failure or success. Include a sanitized fixture/record identifier and evidence disposition, not private content.

# Serialization

Use versioned evidence metadata with original opaque payload/reference unchanged. Preserve fixture/candidate identity, scope, expected result, observed disposition and exact evidence edition. Keep missing, unsupported, NotRun and executed results distinct; no coercion of exact numerical payloads.

# Testing

Proposed fixture SS138-2328 (NotRun): Opaque decimal strings 1.0000000000001 and 1.0000000000002 remain distinct. Assert the stated invariant, not an inferred successful result. Check replay of identical fixture identities does not invent additional owner effects; a missing owner reference leaves evidence incomplete. No live endpoint, real credential, actual authority decision or execution evidence is supplied by this document.
