# ROLLBACK-ELIGIBILITY: release evidence

**Status:** Proposed / NotRun. Not an executable workflow.

## Required release record

Prior qualified manifest, current schema/data/policy compatibility and target readback.

## Pass or block

Retrievable artifact is not enough. Prior writer must be compatible with current committed state and active policy.

The test or provider owner supplies the observation; the release reviewer checks policy and exact candidate bindings independently. Stage and production promotion remain distinct. Required Blocked, NotRun, Failed or missing evidence never qualifies. Do not expose credential material or live customer fixtures.

## Repository context

[cd-rollback.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-rollback.yml) (blob `74a3edd261f762ca6cef1e497818355f885df08f`). See [source observations](../BATCH-028-SOURCE-EVIDENCE.md) for observed limits.
