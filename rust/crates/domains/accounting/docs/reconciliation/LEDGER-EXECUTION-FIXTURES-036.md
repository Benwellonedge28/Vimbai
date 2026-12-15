# Regression specifications 036

Not executed. Each scenario requires authoritative evidence, exact assertions and unchanged financial state on rejection.

| ID | Scenario | Expected |
|---|---|---|
| READ01 | Invalid normal side | Reject rather than credit default |
| READ02 | Missing historical chart account | Incomplete evidence, no guessed sign |
| READ03 | Chart renamed after posting | Historical snapshot remains reproducible |
| READ04 | Reversed date bounds | Reject invalid interval |
| READ05 | Invalid calendar date | Canonical validation rejects |
| READ06 | Closing entry from new consumer | Classify by treatment not source |
| READ07 | Empty account identity | Report integrity/evidence error |
| READ08 | Draft in activity window | Exclude from committed totals |
| READ09 | Truncated journal page | No complete-result claim |
| VAL01 | Balanced six-place amounts | Exact acceptance through Core |
| VAL02 | Seven-place nonrepresentable amount | Reject without rounding |
| VAL03 | Unbalanced by smallest supported unit | Core rejects |
| HASH01 | Historical entry without correction link | Verify original schema |
| HASH02 | Correction link tampered | Verification fails |
| HASH03 | Malformed legacy numeric field | No zero substitution acceptance |
| TAX01 | Agency tax gross 115 tax 15 | Dr 115 Cr revenue 100 Cr liability 15 |
| TAX02 | Entity-borne tax | Apply approved treatment not agency default |
| TAX03 | Nonrecoverable purchase tax | Apply asset or expense policy |
| TAX04 | No tax names and no determination | Indeterminate not zero |
| TAX05 | Explicit zero-rated determination | Accept with evidence |
| RET01 | Return after tax rate changes | Bind original effects and authorised adjustment |
| RET02 | Partial return repeated | No duplicate or excess reversal |
| COM01 | Commit response lost | Resolve same operation identity |
| COM02 | Journal ID without durable receipt | Do not report committed |
