# Consumer dependency evidence and migration qualification — Batch 51

Status: proposed design gates; manifest evidence only. Repository Benwellonedge28/Vimbai, commit a8b5ac33941a5a008718c45c6771f0d78de503d3. No implementation changes.

## Evidence register

All paths below are relative to rust/crates/. Each manifest declares a direct path dependency on vimbai_common.

| ID | Manifest | Git blob | Additional observed dependencies |
|---|---|---|---|
| CE-01 | kernel/ledger-core/Cargo.toml | eabaaa41ba14f10beef819f654a9e4c51fde949e | serde, serde_json, sha2, hex |
| CE-02 | kernel/ledger-services/Cargo.toml | 56d31edc94151502351a4557e4448be5054122cd | ledger-core, store, serde_json |
| CE-03 | domains/accounting/Cargo.toml | ac214b7dd128e38e4a80ebd50d1a0de68f15b3e1 | store, ledger-core, ledger-services, serde, serde_json |
| CE-04 | calculations/treasury_fx/Cargo.toml | 86cf823783766e181dfa69ca27abcf9dd431722e | bigdecimal, serde, serde_json |
| CE-05 | adapters/wire/Cargo.toml | 11294fc89389081140190e2c94ea960ca08fa23a | treasury_fx and other calculation packages, serde, serde_json, bigdecimal |

Manifest evidence does not prove which symbols are used. The following gates are proposed, not passed.

## Consumer-specific gates

* CE-01: inventory actual imports and public type signatures; retain one Money type identity; compare historical canonical journal bytes and hashes against independent fixtures before and after migration. Reject any changed historical commitment. Keep Ledger Core design and source outside this batch.
* CE-02: inventory shared helpers and conversions at service boundaries; exercise duplicate submission, rollback and book isolation against existing integration fixtures. Reject a migration that changes authoritative posting outcomes.
* CE-03: inventory monetary, date and FX helpers; compare journal proposals and statements across historical rates, rounding ties and arbitrary reporting windows. Recognition policy remains Accounting-owned.
* CE-04: distinguish exact monetary inputs from approximate model quantities; identify duplicate algorithms before extraction; qualify discounting, FX and derivative calculations against independent reference vectors with declared tolerances. Never silently cast an approximate result into a posted amount.
* CE-05: capture endpoint schemas and golden payloads; verify old clients can decode unchanged fields, preserve six-decimal journal wire policy, and reject non-finite or out-of-contract values. Any incompatible change requires explicit versioning.

## Migration sequence

1. Capture locked workspace metadata and enumerate all direct and transitive consumers, including feature combinations and separate workspaces. Record source import locations and public reexports. Missing evidence blocks removal of old APIs.
2. Establish baseline tests and independent golden vectors before extraction. Record toolchain, lockfile digest, feature set and fixture provenance.
3. Introduce compatible internal ownership changes behind existing public exports. No reverse dependency from Common to domain, store or application packages. Check graph acyclicity and duplicate type identity.
4. Migrate consumers individually with differential tests; compare both success and failure outcomes. Keep old exports until every affected consumer is qualified.
5. Run workspace checks, integration and cross-backend conformance; retain a rollback path to the last qualified release. Do not rewrite historical records as part of migration.

## Acceptance evidence

For every consumer record manifest blob, import locations, symbol owner, replacement API, compatibility status, test fixture IDs, actual test results and unresolved failures. A manifest-only record is incomplete. No D4 claim is permitted until executable evidence is collected. The existing OVL/CO/DA/FC registers remain authoritative; exact per-finding links must be established after symbol inventory rather than guessed.


## Batch 73 dependency governance

DG-06 and DG-10 require locked consumer compilation and semantic fixtures before shim removal. See `assurance/DEPENDENCY-GOVERNANCE-QUALIFICATION.md` relative to Common root.


## Batch 98 - Consumer migration evidence
Fresh pinned Treasury FX exports, Ledger Core manifest and Wire manifest reviewed. See assurance/COLLECTIVE-CONSUMER-MIGRATION-REVIEW.md for consumer-specific migration gates and acceptance cases. Preserve canonical type identity and historical ledger bytes; no source changes, executable verification or prerequisite promotion.
