# Bank statement imports, overlap, and verified coverage

Design-only, synthetic, NotRun. No live bank access, external imports, journal or payment. [Operations](BATCH-072-OPERATION-INDEX.md) · [Source trace](BATCH-072-SOURCE-TRACE.md) · [Reconciliation](BATCH-072-RECONCILIATION.md) · [Acceptance](BATCH-072-ACCEPTANCE-METHOD.md).

## Pinned behaviors and boundaries

Bank Feed accepts transactions only against a caller-owned connection, deduplicates an external ID on that connection (not across all connections), and stores pending or cleared using its existing feed rules. Legacy MT940 parser closes accepted transactions on a recognized :86: line and does not establish full-format or date coverage. The connection balance route returns fixed placeholder values explicitly. Preserve both shape and meaning on established routes; never use that placeholder as a checkpoint. Accounting bank reconciliation reads posted cash entries only and matches exact amount and direction, preferring reference/date within candidates. This is different from feed duplicate detection and the alternate Banking reconciliation service; matching does not establish an import's coverage or post a missing entry. CSV and OFX below are proposed versioned profiles and not certified source support.

## Model and admission

Bank statement artifact key identifies immutable original bytes/digest and declared source scope; parse edition pins format, dialect, encoding, parser and currency registry revisions and approved account identity mapping. Store raw lexeme/row offset, optional native identifier, typed sign, currency, posting and value dates separately, and observed time; unsupported/malformed inputs and absent mandatory values remain explicit exceptions. Do not default from locale or file name. Input is inert, not execution instructions; contain parse resources, restrict original bytes and redact account details for diagnostics/export. A parser result never creates a bank connection or effects.

A NativeRowKey binds source institution and stable account identity at qualified Book scope plus namespace and native transaction identity. Logical RowVersion binds approved source revision and canonical evidence digest. ArtifactAppearance has separate original row offset/digest and optional canonical identity, so duplicates across F1/F2 keep both sources but consume one economic row. Without trustworthy native identity, group candidates only for authorized review; use explicit cross-format/source alias mapping, never same amount or date. Equal amount with independent native IDs remains distinct. Changed bytes need semantic comparison under approved parser, and if semantic facts differ under same identity quarantine until source-qualified successor evidence is recorded. Pending-to-posted, correction and return use explicit relationships, not last-write-wins.

Coverage is an explicit signed date/sequence/window claim with inclusion/exclusion boundaries, account/currency/time roles, starting checkpoint, ending checkpoint, opening and closing proofs, completeness independent of arithmetic, and row visibility through one cut. Avoid interpreting date gaps as no movement; require a trusted zero-activity assertion or equivalent source proof covering those dates. Missing source after a truncated list or partial import remains unresolved, not zero. Scope validated at admission and current lookup before any evidence release.

## Exact overlap oracle and corrections

| Artifact or cut | Rows and anchor | Exact result |
|---|---|---:|
| F1 | Start USD100, D1 credit USD30, D2 debit USD12 | Closing USD118 if declared coverage proved |
| F2 overlap | Repeats native D2 debit USD12 and introduces D3 debit USD8 | D2 contributes once; D3 is new |
| Merged through D3 | USD100 + USD30 − USD12 − USD8 | Closing USD110 if separately certified |
| Progress from immediately after D2 | USD118 − USD8 | Closing USD110; never subtract D2 again |
| Qualified successor only | Source authority revises old D2 from debit USD12 to USD13 with new supported checkpoints | Successor candidate USD109, not an edit to original USD110 |

An F2 artifact starting *before* D2 needs the correct anchor USD130 and includes D2 once, rather than pairing the before-D2 slice with after-D2 opening USD118. Native row identity precedence and coverage proof independent of arithmetic prevent both duplicate debit and missed real transactions. An unrelated USD12 debit cannot be clipped to manufacture agreement. A verified bank close USD110 and separately qualified posted cashbook close USD108 gives a USD2 unexplained signed difference absent timing/adjustment evidence. Do not invent a fee, income or journal or close discrepancy automatically. Issued snapshots stay immutable even after correction. Accounting approval, fiscal scope and durable Ledger result remain separate; this design does not initiate payment or contact financial institutions.

## Implementation order and release

1. Characterize legacy source routes, MT940 limitation, duplicate-per-connection semantics, fixed placeholder balance and exact reconciliation inputs. New staging routes and capability gates preserve legacy shape without promoting stale labels.
2. Implement versioned exact parsing, securely scoped originals and explicit verified field/row mapping. Use Safe Rust and a companion Markdown per implementation source. Create distinct typed checks for identity, currency roles and first/last inclusion bounds.
3. Implement staged validation, atomic scoped identity/digest dedup and projected coverage. Persist row, original operation/result and outbox with durable version checks; do not rely on in-process guard across import workers. Resolve lost reply through original OpId and current authorized owner read. No fresh command on uncertainty.
4. Model explicit corrections and discrepancies, preserve issued snapshots and capture exact read/exception states. Verify matching to posted cashbook independently; identify optional adjustments as separately qualified.
5. Verify C1/C2 compatibility, archive bytes and restored source maps in isolation, including overlapping IDs and mixed-cut refusal. Keep offline staged results provisional. CI evidence pinned to exact parser, source artifact, backend and released package, with skipped checks NotRun. Disable pilot without deleting original files, bypassing denial or replaying into legacy effects.
