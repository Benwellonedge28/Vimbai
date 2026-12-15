# Signature migration gates 119

Preserve existing signatures until callers are verified; proposed destinations are not implemented. Common and Calculations design contracts only.

## fx_revaluation
Destination: `src/treatments/foreign_currency.rs`. Require authoritative snapshot, currency-specific rates and monetary classification. Delegate arithmetic; select P&L or OCI by policy; stable recognition identity.

## fx_settlement
Destination: `src/treatments/foreign_currency.rs`. Preserve direction and exact principal; difference-only adjustment must not move cash again. Bind settlement evidence and resolve original receipt.

## aged_receivables
Destination: `src/treatments/receivables.rs`. Use authoritative as-of open positions, currency and counterparty; configurable ageing bands; distinguish missing evidence from zero.

## aged_payables
Destination: `src/treatments/payables.rs`. Use authoritative as-of obligations, currency and counterparty; preserve unapplied credits and stable pagination.
