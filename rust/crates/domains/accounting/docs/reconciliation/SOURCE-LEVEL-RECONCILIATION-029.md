# Source-level reconciliation 029
Pinned repository commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575. First 5,000 characters of each Accounting source inspected; remaining bodies and callers unverified.

## Opening balances — blob 14bc686177f32611d599052182b4cf9d92708632
Preserve OPENING reference compatibility, exact wire precision validation, nonempty account lines, nonnegative one-sided amounts, reversal history. Proposed migration identity binds book, opening boundary and approved import manifest; dimensions must not be lost by netting. Ledger Core validates financial effects; adapter commits atomically. Never import opening balances as current income merely to balance. Foreign balances require rate provenance. Existing duplicate-account rejection remains for legacy requests; dimensional expansion requires explicit versioned contract.

## Suspense — blob ef766f769d4ace2c3a6f911a79f99992d46dc68f
Observed correction_for defaults unknown errors to amount; original_entry and complete_reversal double amount and round(2); analyze_suspense rounds corrected balance. Replace automatic unknown treatment with indeterminate; distinguish wrong amount from reversed sides using original entry and intended effect. Compute correction from evidence, not label alone. Preserve historical outputs as legacy analysis, never rewrite committed entries. Delegate arithmetic and precision to Common declared contracts; missing API is a blocker. Simulation is not a posting.

## Stock adjustments — blob fa4a512e67644b91d6e5783b4fa53255cbba3dcf
Preserve explicit direction validation, positive amount, distinct accounts, no cash effect. Existing documentation describes item/day uniqueness and caller-stated valuation. Proposed identity binds authoritative count revision, item/location/lot and accounting basis. Inventory owns quantities and count evidence; Costing owns cost evidence; Accounting decides loss, reversal, purchase omission or other treatment. A surplus is not automatically reversal of expense. Require evidence and approval before preparing intent. Do not duplicate stock register.

## Expenses — blob d46245b83ebf2a4e02fbe2fba8c5577abea58852
Observed expense_identity binds book/reference using Core hash functions; fingerprint excludes created_at and updated_at; expense_replay returns matching receipt or conflict. Preserve equivalent retry and conflicting request behaviour. Verify actual receipt binding and atomic commit in remaining source; do not infer from helper names. Validate cash account mapping and authoritative payment evidence; unpaid expense creates obligation, not cash movement. Taxation supplies tax determination. Separate capitalisation/prepayment from immediate expense. Canonical operation identity and execution contract must replace divergent fingerprint implementations only after compatibility proof.

## Acceptance gates
No new consumer-specific dependency, no duplicate ledger or mathematical engine, no destructive migration, no invented upstream API. Full caller and function-body verification required before implementation.
