# Ledger execution detailed reconciliation 036

Baseline: 2d52888d0b9532e0b9586e251aad44dc9bfca575. Both excerpts cover characters 15001–25000 inclusive; next offset 25001. ledger_book.rs blob b731637df0705af6ef46e90deb17a36e310a53f0; subsidiary_journals.rs blob 2ec9182d9e74ad57acaba8532a9bb11b6a430ba0. Findings are limited to inspected functions.

## Ledger reads and validation
- movements, totals, account_balance and period_activity_from: preserve posted-only exact totals; delegate authoritative retrieval and aggregation to Ledger Services. Bind chart revision, effective interval and recording watermark. No partial totals presented as complete.
- balance_of: reject unknown normal side instead of treating every non-debit value as credit. Historical account metadata must remain resolvable.
- activity_bounds: validates presence only in excerpt; require canonical date validation and ordered interval via Common declared calendar contract. No local calendar implementation.
- posted_activity: excludes closing entries by source name, skips empty account numbers, defaults missing chart to debit interpretation. Replace with explicit treatment classification and historical metadata; surface missing evidence, never invent sign. Preserve exact signed movement and zero omission as versioned view semantics.
- validated_lines: already calls Core validate_exact_lines. Preserve exact validation and six-place lossless wire check; reject unsupported precision rather than round silently. Keep diagnostics separate from canonical amounts.
- entry_payload: correction link included when present; preserve historical schema versions. legacy_payload uses float parsing with zero fallback; preserve verifiable legacy encoding only with explicit provenance and reject malformed evidence. Core owns verification; no independent hash engine.

## Taxed documents
- tax_from_total invokes local taxes::compute_tax and returns zero for empty tax names. Distinguish explicitly exempt/zero-rated from unknown determination; consume Taxation evidence with rule version, jurisdiction, effective date, gross/net basis and recoverability. Do not duplicate Taxation or Common arithmetic.
- post_taxed_lines_payload and post_taxed_payload construct gross sale revenue plus tax expense. For agency collection use net revenue and liability (115 receivable, 100 revenue, 15 liability). For entity-borne taxes apply approved policy; nonrecoverable purchase tax may form asset cost or expense. Preserve historical entries, correct only via authorised adjustment.
- mirror swaps debit and credit on reconstructed lines. A reversal must bind original committed effects, scope, original receipt and remaining reversible amount; a commercial return is not necessarily a full ledger reversal. Partial returns require authoritative allocation and tax adjustment evidence.
- post_taxed and post_taxed_lines call create_entry and return ID; do not infer atomic document commitment from this excerpt. Require established execution path and durable receipt, unknown outcome resolution using same operation identity.

## Implementation gates
No upstream changes. Common and Calculations design/contract-only review. Accounting owns treatment and intent; Ledger Core owns exact integrity; Services owns query/evidence; adapter commits. Full creation, reversal and caller paths remain unverified. No executable tests run.
