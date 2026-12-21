# Ownership

This file owns the proposed Trade documentary interface for Trade legacy import historical identity mapping evidence. Exact planned module `rust/crates/domains/trade/src/interoperability/import/legacy_records.rs`; [Trade master](../../../TRADE-DESIGN.md) line 2406, SHA-256 `d2e13cd2334bec544abcdfbdfb59808af621e9d0687d108a1ec243c3be88de39`. Review pin f92f21c4bca020860b7ecc05f7cb6133a3fa2a87 with prior 136 and 138–143 documentary overlays.



# Does not own

This file does not own establishing or executing the cited owner operation, implementing a duplicate business algorithm, or validating an authoritative result outside its scope. It does not perform trade, payment, customs filing, clearance, financial effects, credential handling, network exchange, live authorization, database mutation or external communication. Common retains exact values and identity primitives, Accounting and Ledger retain authoritative recognition and commitment, and each cited domain retains its own decision and outcome.

# Invariants

Proposed documentary record: `LegacyImportRef{legacy_record_ref,original_owner_ref,canonical_trade_ref_or_absent,mapping_revision}`. Preserve exact owner, original identity, source revision and explicit evidence absence. Specific fixture: same legacy display label describes distinct original IDs; expected: preserve identities, no automatic merge. A Trade reference or local status is never an independent owner receipt or completed business effect.

# Integration

```text
owner-scoped trade metadata or independently reported evidence
    ↓
interoperability/import/legacy_records.rs documentary contract
    ↓
Trade read-side review and owner-aware evidence consumer
```

# Scalability

No semantic limit is imposed on the number of separate Trade legacy import historical identity mapping evidence records. Review batching must preserve owner scope, source snapshot and partial coverage. Missing pages or unknown quantities do not become a complete result. Operational resource profiles remain externally governed.

# Determinism

Identical record identities, cited owner reports and snapshot revisions retain the same documentary disposition: preserve identities, no automatic merge. Display labels and presentation order cannot override exact source identity; changed revisions remain separate evidence.

# Resource safety

Only bounded, synthetic, non-sensitive metadata is reviewed. Do not load private document payloads, actual credentials, live customs data or real financial records. Resource exhaustion or unavailable owner evidence produces explicit partial/unknown review, not a silent truncation, retry or action.

# Errors

The specified fixture discrepancy (same legacy display label describes distinct original IDs) is an attributable documentary finding. Distinguish absent, unknown, stale, malformed and conflicting references. A missing response cannot establish failure, a new operation identity, or a completed effect.

# Serialization

Propose a versioned record envelope containing `LegacyImportRef{legacy_record_ref,original_owner_ref,canonical_trade_ref_or_absent,mapping_revision}`, source owner and review disposition. Preserve opaque identity references, exact typed amount/unit/currency semantics by canonical Common citation, and missing versus null or empty. No executable wire protocol, active configuration or raw sensitive payload is introduced.

# Testing

- `TRADE-144-INTEROPERABILITY-IMPORT-LEGACY-RECORDS-RS-MD` — **NotRun (proposed synthetic case)**: same legacy display label describes distinct original IDs; expected: preserve identities, no automatic merge.
- Round-trip the fixture evidence envelope preserving exact owner-qualified references, revision metadata, and explicit unverified state.

No runtime operation or implementation claim is made. Independent owner interface contracts, governance review and separately executed feature acceptance evidence remain prerequisites for actual operational qualification.
