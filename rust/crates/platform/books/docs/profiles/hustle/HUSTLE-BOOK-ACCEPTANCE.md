# Hustle Book acceptance and pilot gates

**NotRun.** These are design fixtures using synthetic traders, customers and values. Compute reference outcomes independently of implementation. Preserve the exact Book, ownership scope, currency, valuation and reporting policy, before/after state, and the authoritative operation/custody record. Do not claim correctness from a screen alone.

| ID | Fixture | Required outcome |
|---|---|---|
| H-01 | Same USD day: $85 earned, $45 recognized cost of goods sold, $10 other expenses, all complete | $30 profit under the stated policy; display only while the relevant snapshot and policy are known. |
| H-02 | Of H-01, $25 sold on credit, later collected | Sales stay $85; cash from original sales is $60; the later collection lowers debt and raises the recorded account by $25 without new revenue. |
| H-03 | Buy stock within budget; sell only a fraction later | Move quantity and cost using the approved stock/costing owner. Only recognized cost of the sold fraction reaches cost of sales under the named policy. Missing calculation/price basis leaves profit incomplete. |
| H-04 | Remove damaged inventory; record an owner cash withdrawal | Both have separate evidence and authorized intent. Do not label the withdrawal a trading expense or treat damage as sale proceeds. |
| H-05 | Record USD and another currency and leave a required quote missing | Show separable amounts; no cross-currency combined total or fabricated exchange rate. A separately qualified consolidation uses explicit quote provenance, date and rounding. |
| H-06 | Record a cash-to-mobile-money transfer, plus separate explicit fee | Represent movement across the user’s existing external accounts without earnings or payment initiation. Recognize the fee only through existing Accounting rules; reconcile duplicate external evidence. |
| H-07 | Make one scoped sale offline; interrupt before sync; resume and repeat original request | Show explicit local versus sync/confirmed state. Original scoped operation cannot be double-counted; equivocation or changed payload refuses, unknown outcomes remain unresolved until verified. |
| H-08 | Restart or restore from encrypted backup on a qualified authorized host, then try a wrong scope or key | Recover the expected scoped state under valid authorization; invalid proof never opens another Book. Retain restore evidence and do not claim physical recovery or no data loss merely from copy. |
| H-09 | Enter two activities sharing one Book scope and another activity belonging to a different owner | Scoped views do not leak or double-count. No unapproved cross-Book posting, balance netting or customer data transfer. |
| H-10 | Show the same draft receipt to its creator and try to share a different recipient or revision | Allow only purpose- and revision-bound presentation/share through Documents and Security. A saved draft is not proof payment occurred, and never sends automatically. |
| H-11 | Simulate plan expiry and higher turnover | Retain data access and essential offline controls; avoid downgrade that alters financial meaning and do not migrate the Book automatically. Any disabled convenience remains distinguishable from authority or data access. |
| H-12 | Compare same-owner profile expansion to establishing a different financial entity | Same-owner path preserves IDs/history with approved compatibility. New-owner path uses a distinct Book and independently reviewed transfer/opening evidence; old authority cannot silently move. |
| H-13 | Jurisdiction/evidence unknown or policy unavailable | Do not invent a tax rate, license status, obligation, permit or legal classification. Expose a distinct not-qualified state and retain valid unrelated offline recordkeeping. |
| H-14 | Use one core API with Hustle and a second independent Book or test consumer | Both flow through common contracts, scope and Ledger Core; no consumer-name branches, duplicate recognition/store authority or conditional security bypass. |

## Implementation order and non-goals

1. Approve product profile and ADR scope; confirm actual Universal Books, Monetization, catalogue/inventory/costing owner interfaces plus Safe Rust and privacy policies. Confirm whether essential stock and restore are qualified before promising launch scope.
2. Build the admitted offline pilot only when separately authorized. Demonstrate exact day and debt outcomes, cash/credit distinctions, owner withdrawal, non-custodial records, role-denied conditions and interrupted save/restore.
3. Measure pilot usability and reliability before adding pricing and new tiers: record completion, corrections/duplicates found after sync, recovery drills, scoped outcomes and accessibility. Collect minimal approved telemetry; do not expose income or customer data for measurement.
4. Qualify FX consolidation, paid services, analytics, collaboration and migration independently. No company registration, lending, currency transfer, holdings or payout service are part of this profile.
