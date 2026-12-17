# Release readiness acceptance

168 authored operations and 1,512 derived synthetic variants; all NotRun. Use the R1/D1–R2/D2 decision matrix in the [handoff](BATCH-077-RELEASE-QUALIFICATION-HANDOFF.md). Capture exact candidate and observed digests, workflow/run attempts, policy, component/platform and schema, target identity, committed post-cut facts, expected gate classification, and absent side effects. Use NotRun for a skipped case, Blocked for missing proof/authority, Fail for an observed mismatch, Pass only for observed qualifying output; reviewed NotApplicable is not Pass.

Exercise missing Postgres test backend behind green status, missing deployment configuration, same tag different digest, partial canary, unknown operation outcome, compatible S2-expand rollback and incompatible S3-contract hold. Prove isolated archive replay without activating a writer, exposing credentials, or touching production. Packaging and source checks do not execute these tests.
