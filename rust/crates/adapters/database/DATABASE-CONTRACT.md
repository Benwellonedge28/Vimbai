# Ownership

This file owns crate-root persistence boundary: caller-supplied transaction context, atomic storage disposition, recovery reference and stable snapshot semantics. Exact location `rust/crates/adapters/database/DATABASE-CONTRACT.md` is specified in `rust/crates/adapters/database/DATABASE-DESIGN.md` line 367. This is a design-only contract; Database adapters own durable persistence and storage isolation, not caller business semantics, Ledger authority or Security decisions. Storage return state must not be confused with externally qualified financial commitments.

# Does not own

This file does not establish competing authority, grant permissions, evaluate actual confidential records, create runtime behavior, or assert legal, industrial, security or financial effects. Existing approved owner contracts remain authoritative.

# Invariants

- Synthetic write operation loses response after persistence adapter reports unknown result. Required outcome: Retain original operation identity, distinguish durable commit evidence from transport response, do not submit a new logical operation.
- Preserve scoped identities, source version information and unresolved result/status separately from claimed effects.
- A reference alone is not proof of a decision, physical outcome or durable commitment.

# Integration

```text
qualified administrative record references and owner evidence
    ↓
adapters/database/DATABASE-CONTRACT.md
    ↓
database administrative consumer
```

Only documented owner references cross this boundary. Corrections supplement history; no implied authorization or downstream commitment.

# Scalability

No semantic limit is imposed on legitimate record and requirement sets for crate-root persistence boundary: caller-supplied transaction context, atomic storage disposition, recovery reference and stable snapshot semantics. Use bounded work and record incomplete continuation explicitly; no silent truncation or ownership changes.

# Determinism

Pin source identity, scope, original record or request revision and evidence status. Given the same inputs, return the same documentary disposition. New source revisions cannot rewrite earlier evidence.

# Resource safety

Use safe Rust, checked canonical Common types for applicable data, configurable work budgets and scoped synthetic fixtures. No external authority call, protected personal data, machinery operation or real economic transaction is required by this design.

# Errors

Distinguish unknown evidence, incompatible scope, conflicting revision, unsupported edition and exhausted budget. Do not reinterpret an unresolved result as success, permission or accepted economic outcome.

# Serialization

Preserve typed source identity, original revision, scope, recorded/effective times where supplied and explicit unavailable status. Use existing approved wire/storage contracts; no competing serializer, raw confidential content or implied qualification.

# Testing

Proposed EXT139-2725 (NotRun). Fixture: Synthetic write operation loses response after persistence adapter reports unknown result. Expected: Retain original operation identity, distinguish durable commit evidence from transport response, do not submit a new logical operation. Evaluate documented scoped identities and source states, not only counts or display labels. No runtime execution is asserted.
