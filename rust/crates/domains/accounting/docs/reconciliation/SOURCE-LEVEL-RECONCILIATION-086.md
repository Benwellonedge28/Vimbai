# Batch 086 — source reconciliation

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`.

Read ranges (character offsets): bookkeeping.rs 20001–25000; taxes.rs 30001–35000; tax_ledger.rs 30001–31215 (EOF). Blobs respectively `983a9285e96cae8dc042f0d7b786034143fca058`, `d3f16760b78d8f5818cd7df7d0d7e31c1afd9f1d`, `6dd7bab7151b1687656b7060d1582df4a88effe6`.

Observed: control-account totals and displayed balances use different branches; interest appears in detail but not aggregate; compound tax skips absent dependencies and may provision an expense account during compute; tax ledger tests preserve configured zero-movement tax visibility.

## Control account movement consistency
Source: `bookkeeping.rs`. Target: Use one classified signed movement stream for totals and before/after balances. Reject unresolved kinds rather than silently dropping them.

## Control account classification
Source: `bookkeeping.rs`. Target: Resolve account role and economic substance; do not default unknown account types to creditors.

## Control account interest
Source: `bookkeeping.rs`. Target: Apply recognised interest consistently to detail and aggregate.

## Control account contra
Source: `bookkeeping.rs`. Target: Bind contra to both obligations and authoritative effects.

## Control account provenance
Source: `bookkeeping.rs`. Target: Separate hypothetical caller inputs from authoritative snapshot.

## Control account scope
Source: `bookkeeping.rs`. Target: Bind currency, book, interval and counterparty dimensions.

## Control account ordering
Source: `bookkeeping.rs`. Target: Use stable ledger ordering and explicit before/after fields.

## Control account completeness
Source: `bookkeeping.rs`. Target: Use complete paginated snapshot rather than fixed 2000 retrieval.

## Compound tax prerequisites
Source: `taxes.rs`. Target: Taxation resolves dependency closure and applicability.

## Compound tax identity
Source: `taxes.rs`. Target: Resolve unique rule revisions, not display names.

## Compound tax rounding
Source: `taxes.rs`. Target: Consume explicit rounding and residual allocation evidence.

## Compound tax simulation
Source: `taxes.rs`. Target: Evaluation must not provision accounts or persist changes.

## Compound tax agency
Source: `taxes.rs`. Target: Accounting selects agency versus own expense treatment.

## Compound tax historical rules
Source: `taxes.rs`. Target: Bind effective policy and dependency revisions.

## Compound tax base
Source: `taxes.rs`. Target: Consume statutory base and discount treatment from Taxation.

## Compound tax precision
Source: `taxes.rs`. Target: Use Common declared arithmetic and explicit rate precision.

## Tax zero movement
Source: `tax_ledger.rs`. Target: Preserve configured obligation visibility with confirmed zero distinguished from missing evidence.

## Tax shared account
Source: `tax_ledger.rs`. Target: Keep obligation identities separate from ledger account.

## Tax ambiguous settlement
Source: `tax_ledger.rs`. Target: Preserve explicit selection when multiple obligations exist.

## Tax historical rate
Source: `tax_ledger.rs`. Target: Report rate revisions applicable to movements, not a single current rate.

## Tax settlement replay
Source: `tax_ledger.rs`. Target: Resolve stable operation identity before balance reevaluation.

## Tax settlement conflict
Source: `tax_ledger.rs`. Target: Reject conflicting payload for same operation identity.

## Tax ledger scope
Source: `tax_ledger.rs`. Target: Bind authority, jurisdiction, denomination and snapshot.

## Tax settlement noncustody
Source: `tax_ledger.rs`. Target: Record observed payment only through established posting path.

Ownership: Accounting treatment; Taxation statutory rules; Common declared arithmetic; Ledger Services snapshots; Ledger Core validation; adapter commitment. No upstream Rust inspected.
