# Signature migration gates 118

Preserve existing signatures until callers are verified; proposed destinations are not implemented. Common and Calculations design contracts only.

## depreciation
Destination: `src/treatments/assets.rs`. Use effective asset evidence and policy-defined coverage; preserve MonthPostingError and explicit partial batch outcomes. Resolve original receipt before retry; distinguish unposted from unknown.

## opening_balances
Destination: `src/treatments/corrections.rs`. Bind opening identity to book and migration scope; validate exact balanced effects through Core; preserve historical provenance and never overwrite committed history.
