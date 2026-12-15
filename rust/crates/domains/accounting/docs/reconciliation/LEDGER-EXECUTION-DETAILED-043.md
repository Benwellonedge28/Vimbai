# Ledger execution reconciliation 043

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Both accounting source excerpts cover characters 85001–95000. Ledger blob `b731637df0705af6ef46e90deb17a36e310a53f0`; subsidiary blob `2ec9182d9e74ad57acaba8532a9bb11b6a430ba0`. Tests inspected, not executed.

## Decisions

- **Cash opening:** Preserve historical posted opening; require complete snapshot and historical cash membership.
- **Closing cash:** Preserve exact opening plus movement identity; reconcile to same-snapshot ledger balance.
- **Unknown classification:** Return signed unclassified residual, evidence and incomplete status, not just count.
- **Grouping:** Group by stable account and dimension identity, not display name.
- **Zero net cash:** Exclude internal cash transfers only; retain gross external flows where required even if net zero.
- **Mixed journal:** Require explicit allocation evidence for cash and noncash effects; do not infer all counterpart movements are cash.
- **Cashbook comparison:** Compare identical scope, currency, effective time and recording watermark.
- **Historical membership:** Include formerly active accounts when qualifying at the relevant date.
- **Settlement:** Preserve document-linked debt clearance without duplicate income; validate remaining obligation.
- **Tax bounds:** Preserve applicable amount checks; distinguish inclusive and exclusive tax and authoritative tax evidence.
- **Closed period:** Preserve refusal for protected intervals, including draft promotion; no mandatory close for queries.
- **Atomic writes:** FakeGraph scripted separate writes do not prove atomicity; test durable adapter outcomes and recovery.

Accounting owns cash-flow treatment and policy; Ledger Services owns authoritative movements and snapshot queries; Core owns integrity; adapter owns durable commit. Common and Calculations remain unchanged. Preserve existing test coverage by preserve/extend/correct/relocate/equivalent replacement classification. Existing gross VAT expectations require policy-correct replacement, not silent removal. No consumer-specific dispatch.
