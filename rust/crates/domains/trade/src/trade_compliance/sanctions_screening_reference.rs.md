# Ownership

This file owns the design-only documentary contract for opaque screening outcome citation only, no screening methods or lists. Exact master `rust/crates/domains/trade/TRADE-DESIGN.md` line 1752 lists planned source `rust/crates/domains/trade/src/trade_compliance/sanctions_screening_reference.rs`. Trade records commercial transaction/lifecycle evidence; Compliance owns any indicated independent qualified result. This contract describes the record and cross-owner evidence association, not physical or legal operation.

# Does not own

No customs approval, legal determination, risk-model policy, sanctions-screening procedure, controls enforcement, financial recognition, funds custody/payment, stock movement, surveillance or actual external action. Other authorities remain independent; no competing calculation, accounting, ledger or security engine.

# Invariants

- Screening request recorded, owner result absent. Required documentary outcome: No clearance or match inferred.
- Preserve original transaction/operation identity, scoped source and edition, result type, accepted receipt reference and missing/disputed/provisional state distinctly. Request, eligibility/approval, observation, accepted outcome and externally evidenced commitment are not equivalent.
- Owner result must match exact original identity and revision; equal amounts, matching labels or transport acknowledgement cannot qualify it. Unknown after handoff retains original identity; no invented commitment, reversal or completed result.

# Integration

```text
trade documentary intent/observation and independent qualified source evidence
    ↓
trade_compliance/sanctions_screening_reference
    ↓
Compliance evidence/result references and Trade documentary consumer
```

Use declared scoped source/reference identities and versioned owner evidence. Actual owner business decisions and result qualification remain behind approved authoritative contracts. No legal processing or live procedures are specified.

# Scalability

No semantic limit is imposed on legitimate scoped documentary records for opaque screening outcome citation only, no screening methods or lists. Use bounded work and explicit incomplete coverage; unresolved references must not quietly disappear.

# Determinism

Pin original record identity, source context/edition, currency and unit where supplied, and independently reported evidence references. Equal documentary inputs yield equal status and limitations; later revisions do not overwrite historical outcomes.

# Resource safety

Use safe Rust and bounded synthetic fixture references, exact authoritative Common Money and unit types where applicable. No actual contact, external service, protected personal data, sensitive authority materials, payment or physical movement is required.

# Errors

Missing evidence, unknown owner outcome, conflicting identity/revision, incompatible measurement or source scope and explicit rejection remain distinguishable. Do not convert unknown into zero, successful acceptance, legal permission, settlement or posted effect.

# Serialization

Preserve scoped original IDs, source revision, recorded/effective date references, opaque owner result/receipt kind, typed currency/units and precision where relevant, explicit unknown/disputed status. Reuse existing approved record representations rather than duplicate source owner wire contracts.

# Testing

Proposed EXT144-TRADE-1752 (NotRun). Synthetic fixture: Screening request recorded, owner result absent. Expected: No clearance or match inferred. Check exact source identity, scope, revision and independently qualified result references, not merely equal labels, values or counts. No runtime implementation, external legal operation, physical or financial effect executed.
