# Batch 087 operation and acceptance register

45 authored operation contracts, 540 derived synthetic acceptance cases. All NotRun. See [acceptance method](BATCH-087-ACCEPTANCE-METHOD.md), [implementation handoff](BATCH-087-HUSTLE-RELEASE-HANDOFF.md), [source trace](BATCH-087-SOURCE-TRACE.md) and [reconciliation](BATCH-087-RECONCILIATION.md).

## Expand and preserve

| Authored contract | Acceptance IDs |
|---|---|
| [Explicit schema mode](batch-087-operations/schema/explicit-schema-mode.md) | B087-schema-explicit-schema-mode-01 through -12 |
| [Independent expansion](batch-087-operations/schema/independent-expansion.md) | B087-schema-independent-expansion-01 through -12 |
| [Old new schema test](batch-087-operations/schema/old-new-schema-test.md) | B087-schema-old-new-schema-test-01 through -12 |
| [No old writer assumption](batch-087-operations/schema/no-old-writer-assumption.md) | B087-schema-no-old-writer-assumption-01 through -12 |
| [Provisional body retention](batch-087-operations/schema/provisional-body-retention.md) | B087-schema-provisional-body-retention-01 through -12 |
| [Frozen wire derivative](batch-087-operations/schema/frozen-wire-derivative.md) | B087-schema-frozen-wire-derivative-01 through -12 |
| [Legacy null scope exclusion](batch-087-operations/schema/legacy-null-scope-exclusion.md) | B087-schema-legacy-null-scope-exclusion-01 through -12 |
| [Resumable chunk](batch-087-operations/schema/resumable-chunk.md) | B087-schema-resumable-chunk-01 through -12 |
| [Source parity](batch-087-operations/schema/source-parity.md) | B087-schema-source-parity-01 through -12 |
| [Append-only cutover record](batch-087-operations/schema/append-only-cutover-record.md) | B087-schema-append-only-cutover-record-01 through -12 |

## Verified isolated restore

| Authored contract | Acceptance IDs |
|---|---|
| [Cut qualification](batch-087-operations/restore/cut-qualification.md) | B087-restore-cut-qualification-01 through -12 |
| [Archive actual size](batch-087-operations/restore/archive-actual-size.md) | B087-restore-archive-actual-size-01 through -12 |
| [Scoped archive key custody](batch-087-operations/restore/scoped-archive-key-custody.md) | B087-restore-scoped-archive-key-custody-01 through -12 |
| [Isolated restore target](batch-087-operations/restore/isolated-restore-target.md) | B087-restore-isolated-restore-target-01 through -12 |
| [Read-only restore](batch-087-operations/restore/read-only-restore.md) | B087-restore-read-only-restore-01 through -12 |
| [Device replacement activation](batch-087-operations/restore/device-replacement-activation.md) | B087-restore-device-replacement-activation-01 through -12 |
| [Missing receipt fixture](batch-087-operations/restore/missing-receipt-fixture.md) | B087-restore-missing-receipt-fixture-01 through -12 |
| [Restore challenge negative bytes](batch-087-operations/restore/restore-challenge-negative-bytes.md) | B087-restore-restore-challenge-negative-bytes-01 through -12 |
| [No live overwrite](batch-087-operations/restore/no-live-overwrite.md) | B087-restore-no-live-overwrite-01 through -12 |
| [Restored history parity](batch-087-operations/restore/restored-history-parity.md) | B087-restore-restored-history-parity-01 through -12 |

## Receipt lineage and cuts

| Authored contract | Acceptance IDs |
|---|---|
| [Admission receipt binding](batch-087-operations/receipt/admission-receipt-binding.md) | B087-receipt-admission-receipt-binding-01 through -12 |
| [Posted provenance separate](batch-087-operations/receipt/posted-provenance-separate.md) | B087-receipt-posted-provenance-separate-01 through -12 |
| [Unknown restore lookup](batch-087-operations/receipt/unknown-restore-lookup.md) | B087-receipt-unknown-restore-lookup-01 through -12 |
| [Idempotent post-cut import](batch-087-operations/receipt/idempotent-post-cut-import.md) | B087-receipt-idempotent-post-cut-import-01 through -12 |
| [Duplicate conflicting data](batch-087-operations/receipt/duplicate-conflicting-data.md) | B087-receipt-duplicate-conflicting-data-01 through -12 |
| [Revoked receipt grant after restore](batch-087-operations/receipt/revoked-receipt-grant-after-restore.md) | B087-receipt-revoked-receipt-grant-after-restore-01 through -12 |
| [Distinct similar amounts](batch-087-operations/receipt/distinct-similar-amounts.md) | B087-receipt-distinct-similar-amounts-01 through -12 |
| [Cross-authority mixed cut](batch-087-operations/receipt/cross-authority-mixed-cut.md) | B087-receipt-cross-authority-mixed-cut-01 through -12 |

## Qualification and capability switches

| Authored contract | Acceptance IDs |
|---|---|
| [Immutable candidate ID](batch-087-operations/release/immutable-candidate-id.md) | B087-release-immutable-candidate-id-01 through -12 |
| [Independent release switches](batch-087-operations/release/independent-release-switches.md) | B087-release-independent-release-switches-01 through -12 |
| [Android restart gate](batch-087-operations/release/android-restart-gate.md) | B087-release-android-restart-gate-01 through -12 |
| [Server replay gate](batch-087-operations/release/server-replay-gate.md) | B087-release-server-replay-gate-01 through -12 |
| [Adapter interruption witness](batch-087-operations/release/adapter-interruption-witness.md) | B087-release-adapter-interruption-witness-01 through -12 |
| [Postgres dependency classification](batch-087-operations/release/postgres-dependency-classification.md) | B087-release-postgres-dependency-classification-01 through -12 |
| [Prior artifact proofs](batch-087-operations/release/prior-artifact-proofs.md) | B087-release-prior-artifact-proofs-01 through -12 |
| [Release quarantine](batch-087-operations/release/release-quarantine.md) | B087-release-release-quarantine-01 through -12 |

## Compatible rollback and roll-forward

| Authored contract | Acceptance IDs |
|---|---|
| [Writer fence](batch-087-operations/rollback/writer-fence.md) | B087-rollback-writer-fence-01 through -12 |
| [Old routing compatibility](batch-087-operations/rollback/old-routing-compatibility.md) | B087-rollback-old-routing-compatibility-01 through -12 |
| [Roll-forward required](batch-087-operations/rollback/roll-forward-required.md) | B087-rollback-roll-forward-required-01 through -12 |
| [Post-cut receipts](batch-087-operations/rollback/post-cut-receipts.md) | B087-rollback-post-cut-receipts-01 through -12 |
| [Independently held posting](batch-087-operations/rollback/independently-held-posting.md) | B087-rollback-independently-held-posting-01 through -12 |
| [Ambiguous uptime outcome](batch-087-operations/rollback/ambiguous-uptime-outcome.md) | B087-rollback-ambiguous-uptime-outcome-01 through -12 |
| [Rollback test on disposable data](batch-087-operations/rollback/rollback-test-on-disposable-data.md) | B087-rollback-rollback-test-on-disposable-data-01 through -12 |
| [Rollback evidence class](batch-087-operations/rollback/rollback-evidence-class.md) | B087-rollback-rollback-evidence-class-01 through -12 |
| [Legacy preserved response](batch-087-operations/rollback/legacy-preserved-response.md) | B087-rollback-legacy-preserved-response-01 through -12 |
