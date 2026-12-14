
## Revision 135 — Tax source reconciliation

Pinned source commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`. All eleven tax Rust files retrieved to EOF through repository context; targeted inspection only. Overall 170/179 retrieved; 0/300 findings closed.

| Source under tax/src | Blob SHA | Required design correction |
|---|---|---|
| `capital_gains.rs` | `56d4d9d10161ffc913f2d9cad97a57e171a10941` | Preserve capital gains arithmetic; statutory treatment outside. |
| `corporate.rs` | `0348f37436fc0b96e6edc1434f4f3992ae57789e` | Default Zimbabwe brackets and fixed 15% branch; supplied versioned bands, exact arithmetic. |
| `filings.rs` | `1d0b89c57eacc1e5b63dbaa23402785801d8e3a6` | Invalid numeric values become zero; filing policy outside. |
| `group.rs` | `5f95464e6c2f1e79100e8e1ca386f819752eed1a` | Group income times rate; eligibility and consolidation outside. |
| `lib.rs` | `bddcbaf4f2b5979908e85d0b45f60d4783019b32` | Preserve JSON interfaces; reject malformed numeric inputs. |
| `rd_credit.rs` | `7178b496a86ab0f56967bc33186f7639cfebb743` | Preserve regular and alternative credit arithmetic; qualifying costs and method supplied. |
| `returns.rs` | `13723bcdecf4e7f743169a19dbb7055002766b64` | Missing adjustments, deferred tax and credits default zero; Accounting and Taxation own treatment. |
| `risk.rs` | `a5df45fba305c2200909c03bd0e00adf57824e76` | Fixed monetary risk thresholds; Risk policy outside. |
| `service.rs` | `5360444b7392a46d5cf56c3d594f00dbdd5da513` | Integer division 12/number before float conversion; missing income zero; fixed 5% transfer pricing threshold. |
| `statutory.rs` | `e13f5ab82cd6d16ce6de5c32487cd0af6ac7e82d` | Net tax divided by four; payment schedule supplied by Taxation and Calendar. |
| `transfer_pricing.rs` | `b7fa7eca3254f93e3465b0ffe9451188eb66b5a9` | Missing comparable price defaults to transaction; fixed 5% threshold; explicit missing evidence. |

Retain progressive bands, inclusive tax and compound tax as provisional specialist candidates. Protect R&D credit and capital gains until canonical equivalence is proven. Taxation owns jurisdiction, eligibility, rates, filing and payment policy; Accounting owns recognition; Risk owns classifications; Common owns exact Money, rounding, generic arithmetic and calendar. No changes to those components. Validate ordered nonoverlapping bands, explicit gaps, open-ended final band, rates and currency; distinguish missing from zero. Use explicit rounding stage and conserve band totals. Fixture: 7000 over seven months annualized proportionally = 12000, not 7000; reject zero period. Illustrative bands 0–10000 at 0%, 10000–20000 at 10%, excess at 20%: 25000 yields 2000. These are not statutory rates. Preserve existing interfaces until consumer migration and independent tests. OVL-061,062,069,078,116,154,210 remain open. No Rust tests executed. Next: nine tax_reporting files.
