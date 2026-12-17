# RUN-CANDIDATE-BINDING: release evidence

**Status:** Proposed / NotRun. Not an executable workflow.

## Required release record

Run and attempt IDs, source commit, build inputs, produced artifact digests and manifest.

## Pass or block

All required outcomes bind exact candidate bytes; separate rebuild at same commit cannot inherit unrelated evidence.

The test or provider owner supplies the observation; the release reviewer checks policy and exact candidate bindings independently. Stage and production promotion remain distinct. Required Blocked, NotRun, Failed or missing evidence never qualifies. Do not expose credential material or live customer fixtures.

## Repository context

[cd-staging.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-staging.yml) (blob `c5f14247fcbb00f757ea5c4a7938ac4bcfb0648b`); [cd-production.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/cd-production.yml) (blob `2cc32c419b14c332994d193ca188509a45883159`). See [source observations](../BATCH-028-SOURCE-EVIDENCE.md) for observed limits.
