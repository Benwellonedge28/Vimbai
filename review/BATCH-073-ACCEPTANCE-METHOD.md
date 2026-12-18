# Receivables loss and recovery acceptance

168 authored operations and 1,512 derived synthetic variants, all NotRun. Use C0–C3 in the [handoff](BATCH-073-RECEIVABLES-LOSS-RECOVERY-HANDOFF.md). Capture applicable scopes, exact source IDs/cuts and tenant access, signed values, invoice face, gross/allowance/net, evidence receipts, expected and observed results and forbidden owner effects. Missing proof Blocked, mismatch Fail, skipped NotRun, Pass only from observed evidence. Reviewed NotApplicable is not Pass.

Test USD20 estimate vs posted allowance independently, USD30 write-off only after qualified evidence, USD5 recovery against the written-off slice and no reopening of AR70. Verify wrong scope, stale allowance, missing due terms, closed period, interruption, duplicate credit and recovery against live AR as distinct cases. No real accounts, collections or journal posts. ZIP validation does not execute application tests.
