# Implementation assets and test allocation — 109

All paths below are proposed; no empty files or fabricated schemas are shipped. Schema authoring is gated on upstream contract verification.

- `assets/policies/README.md`: Policy revision, applicability and provenance; no statutory rule duplication.
- `assets/statements/README.md`: Versioned statement line semantics and completeness requirements.
- `assets/chart/README.md`: Accounting role templates, not ledger account records.
- `contracts/accounting-decision.schema.json`: Accounting-owned decision envelope referencing canonical external schemas.
- `contracts/accounting-statement.schema.json`: Accounting-owned statement semantic envelope with snapshot and completeness references.
- `tests/lifecycle_contract.rs`: Approval, commitment, uncertain outcomes and retries.
- `tests/correction_contract.rs`: Linked correction, estimate revision and historical preservation.
- `tests/consumer_independence.rs`: Unknown authorised consumer without engine changes.
- `tests/migration_equivalence.rs`: Legacy caller compatibility and historical fixtures.
- `tests/dependency_boundaries.rs`: No consumer dependencies or duplicate upstream authority.

## Cutover gates
1. Inventory actual public functions and callers at pinned revision.
2. Bind declared upstream contracts; record missing interfaces.
3. Capture historical fixtures with provenance and classify defects separately.
4. Implement shared engine and adapters before migrating specialised treatments.
5. Verify exact outcomes, authorisation and receipt binding; compare historical outputs.
6. Retire legacy paths only after caller migration and rollback rehearsal.

No executable tests have been run. The six acceptance cases in the lifecycle contract are new documented scenarios.
