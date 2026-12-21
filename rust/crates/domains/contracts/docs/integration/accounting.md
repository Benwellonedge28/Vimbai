# Ownership

This file owns the contracts docs/integration design for Accounting-owned treatment and statement references. Exact planned path rust/crates/domains/contracts/docs/integration/accounting.md; pinned master rust/crates/domains/contracts/CONTRACTS-DESIGN.md:3443 (ad1ab92eba34d692aa4ab992876ee5d7a72c7b52). This document describes the owner-local business record or independently supplied evidence, not verified runtime behavior.

# Does not own

This file does not own Common exact Money or pure calculations, Accounting treatment, Ledger posting or result authority, other domain records, identity, authorization, legal determination, actual external communication, stock/payment execution or protected/private information. Each existing owner remains authoritative.

# Invariants

- Accounting owns financial meaning and reports; local record is not recognized effect.
- Bind domain record identity, original Book/scope, source edition, record status and independent result evidence distinctly. A local record cannot create independent owner authority, posting or actual business effect.
- Preserve past revisions, unresolved source references and partial coverage; no inferred equivalence based on label or amount.

# Integration

```text
contracts scoped business records and externally supplied owner references
   ↓
docs/integration/accounting documentary boundary
   ↓
contracts consumer and independent downstream owner
```

Read-side/reference output does not execute a business operation or grant authority.

# Scalability

No semantic limit is imposed on eligible contracts docs/integration records or historical revisions. Bounded pages use stable identity and source cut; interrupted reads report incomplete coverage and continuation without dropping unresolved items.

# Determinism

For the same contracts scope, original record identity, explicit source revision and independently reported observations, produce equal documentary projections regardless of encounter order. Do not silently prefer current clock or display label over source evidence.

# Resource safety

Safe Rust and configured bounded review-read budgets; preserve exact canonical values and classified metadata. No credential, private payload, actual financial/stock mutation, external service operation or operational authority here. Release temporary review resources on cancellation.

# Errors

Distinguish malformed or missing reference, scope mismatch, conflicting source version, incomplete coverage and unknown external result. Retain original identity and observed evidence without default posting, settlement or permission.

# Serialization

Logical role fields: accounting proposal ref, treatment edition, independent accounting result. These are interface responsibilities, not a new physical schema. Use versioned canonical references with explicit unknown/absent/withheld versus zero and preserve predecessor context.

# Testing

Proposed isolated contracts/docs/integration/accounting acceptance fixture (NotRun): A domain event with numeric agreement but missing accounting outcome stays unconfirmed. Check exact scope, source revision, interruption and repeat reading without creating doubled records. Documentary verification is not an executed feature or authorization.
