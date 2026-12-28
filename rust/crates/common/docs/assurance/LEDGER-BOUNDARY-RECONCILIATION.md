# Common–Ledger Core boundary reconciliation — Batch 42

Status: proposed corrective design; static inspection, not implementation or qualification.
Baseline: a8b5ac33941a5a008718c45c6771f0d78de503d3.

## Source evidence
- rust/crates/kernel/ledger-core/Cargo.toml (blob eabaaa41ba14f10beef819f654a9e4c51fde949e): Common, serde, serde_json, sha2, hex; no database dependency.
- rust/crates/kernel/ledger-core/src/lib.rs (blob cb8a40c66fbf9e23f024b88a51705eb0456ffba2): forbid unsafe; analytics, double_entry, hash_chain, reversal; exports LEDGER_SCALE and validation functions.
- rust/crates/adapters/database/src/amounts.rs (blob 9c6bebdd66840bbac5332aa00a9a12ca4c80386f): amount and stored_amount convert JSON numbers via as_f64().unwrap_or(0.0); stored_amount defaults absent/null to zero; wire uses to_fixed(6).

## Required contracts
1. Common owns exact decimal representation and checked arithmetic. Wire owns lexical decoding; accept exact decimal strings, and legacy numeric tokens only when exact lexical representation is available. Reject ambiguous or invalid values without fallback. Never reconstruct original precision from f64.
2. Ledger Core owns posting validation and canonical journal scale. Preserve current six-place contract; reject nonzero excess digits before posting, accept redundant trailing zeros. Do not impose this scale on every internal calculation.
3. Database owns persistence and atomicity, not monetary semantics. Distinguish required, optional and explicitly defaulted fields; historical corrupt records must produce a diagnostic, not a zero balance. No automatic rewrite of historical postings.
4. Output encoding must distinguish journal amounts from higher-precision working amounts. A journal serializer must validate representability before formatting; any report rounding must name its policy and remain nonauthoritative.
5. Ledger Core owns commitment protocol, including canonical field order, domain separation and versioning. Shared cryptographic provider may supply primitives only. Existing sha2 dependency remains until compatibility evidence supports migration. Do not rehash historical entries silently.
6. Dependency direction: ledger core -> common; adapters/application -> ledger core and common as needed; common must not import ledger core, database or domain crates. Preserve public compatibility during staged migration.

## Acceptance evidence required
- Exact round trip of 123456789012345678901.123456 through client, wire, persistence and replay.
- Reject 0.0000001 on journal input, accept 1.0000000; no silent rounding.
- Reject malformed, absent required, nonfinite and ambiguous numeric inputs; optional zero only with explicit schema.
- Balanced and unbalanced journals tested with amounts differing by one journal quantum.
- Cross-backend canonical commitment vectors; historical chain verification before and after migration.
- Compile workspace and run unit, property, integration and backend conformance tests; no D4 claim until evidence recorded.

## Next inspection
Read double_entry.rs, hash_chain.rs, reversal.rs, analytics and wire/database consumers in full at the same commit. Confirm exact parser and commitment implementation before proposing code changes. No source code or accepted ADR changed in this batch.


## Batch 75 — Migration qualification

MR-05/08 preserve journal commitments and distinguish party projection migration from authoritative replay. See `assurance/MIGRATION-LEGACY-RETIREMENT-QUALIFICATION.md` relative to Common root.
