# Source reconciliation 136


## Revision 136 — Tax Reporting source evidence

Pinned source commit `77fab4aae4704665ce848f2b9cacdaf500b8b285`. Initial HTTP 503; smaller batch retry succeeded. Nine files retrieved to EOF, targeted inspection only.

| Source | Blob SHA | Reconciliation |
|---|---|---|
| `tax_reporting/src/credit.rs` | `f8aacbb0ffe35001785d8ae76105c894b473d13a` | Qualifying expenditure times supplied regular and alternative rates; reconcile with tax/rd_credit; preserve both results and explicit eligibility. |
| `tax_reporting/src/grants.rs` | `7cf8fb16b4e70ecbc6cc64a63aec4ab9b3e9202e` | Recognition belongs to Accounting; preserve numerical allocation over supplied useful life and conditions. |
| `tax_reporting/src/group.rs` | `f41bde113ba8fb8edd45edd74d3f1a809b783dce` | Consolidated income times supplied group rate duplicates tax/group; Taxation determines scope and loss eligibility. |
| `tax_reporting/src/lib.rs` | `6acdb6d3a75ab9407000fffee7f6e7fc5f100df1` | Protect exports until consumer migration. |
| `tax_reporting/src/provision.rs` | `f12a7c50b0287fea7911c65d7784a0e29fe51b80` | Current tax floors taxable income at zero; temporary differences use absolute difference times statutory rate. Verify sign, recovery rate and recognition with Accounting and Taxation; no universal floor. |
| `tax_reporting/src/risk.rs` | `a5d1662bf61ff8c3e89993a8dad5bf4d5b0e74da` | Duplicates tax/risk thresholds 25000,100000,500000 overall and 10000,50000,250000 individual. Risk supplies currency-aware policy; Common supplies probability-weighted arithmetic. |
| `tax_reporting/src/tests.rs` | `db41a7a8782d56fe0d2f99b00c54a33c1990fcfe` | Retrieved to EOF; preserve tests; detailed assertions and execution pending. |
| `tax_reporting/src/vat.rs` | `f3657575a83c2d99f12cfabf636f3b21d87532e6` | Preserve input/output VAT arithmetic; Taxation determines recoverability and return preparation. |
| `tax_reporting/src/xbrl.rs` | `515166d5e1e9c22819026608681c3b5b5666d953` | Reporting owns taxonomy and XBRL generation; preserve compatibility. |

Fixtures: inclusive 1150 at supplied 15% gives net 1000 and tax 150; exclusive 1000 gives gross 1150. Qualified expenditure 1000 at supplied 10% and 15% gives 100 and 150 respectively; eligibility and selection external. Use exact Money, explicit rounding and typed missingness.

179/179 Rust files and 16/16 manifests retrieved across 16 packages; 17 Common and 49 Domain design reviews previously completed. Retrieval is not exhaustive semantic verification. Tax Reporting remains transitional; no deletion authorized. OVL-061,062,069,074,078,116,154,210 remain open; 0/300 closed. Next: cross-package capability and dependency reconciliation, canonical API and consumer verification, independent tests. No Rust or repository changes.
