# Ownership

This file owns the projects docs/initiation design for business case proposal and evidence reference. Exact planned path rust/crates/domains/projects/docs/initiation/business_case.md; pinned master rust/crates/domains/projects/PROJECTS-DESIGN.md:3776 (ad1ab92eba34d692aa4ab992876ee5d7a72c7b52). This document describes the owner-local business record or independently supplied evidence, not verified runtime behavior.

# Does not own

This file does not own Common exact Money or pure calculations, Accounting treatment, Ledger posting or result authority, other domain records, identity, authorization, legal determination, actual external communication, stock/payment execution or protected/private information. Each existing owner remains authoritative.

# Invariants

- Business case is advisory, not expenditure authority.
- Bind domain record identity, original Book/scope, source edition, record status and independent result evidence distinctly. A local record cannot create independent owner authority, posting or actual business effect.
- Preserve past revisions, unresolved source references and partial coverage; no inferred equivalence based on label or amount.

# Integration

```text
projects scoped business records and externally supplied owner references
   ↓
docs/initiation/business_case documentary boundary
   ↓
projects consumer and independent downstream owner
```

Read-side/reference output does not execute a business operation or grant authority.

# Scalability

No semantic limit is imposed on eligible projects docs/initiation records or historical revisions. Bounded pages use stable identity and source cut; interrupted reads report incomplete coverage and continuation without dropping unresolved items.

# Determinism

For the same projects scope, original record identity, explicit source revision and independently reported observations, produce equal documentary projections regardless of encounter order. Do not silently prefer current clock or display label over source evidence.

# Resource safety

Safe Rust and configured bounded review-read budgets; preserve exact canonical values and classified metadata. No credential, private payload, actual financial/stock mutation, external service operation or operational authority here. Release temporary review resources on cancellation.

# Errors

Distinguish malformed or missing reference, scope mismatch, conflicting source version, incomplete coverage and unknown external result. Retain original identity and observed evidence without default posting, settlement or permission.

# Serialization

Logical role fields: project ref, case version, assumption refs, review ref. These are interface responsibilities, not a new physical schema. Use versioned canonical references with explicit unknown/absent/withheld versus zero and preserve predecessor context.

# Testing

Proposed isolated projects/docs/initiation/business_case acceptance fixture (NotRun): Proposal with missing approval result remains pending. Check exact scope, source revision, interruption and repeat reading without creating doubled records. Documentary verification is not an executed feature or authorization.
