# PROVIDER-SKIP-ACCOUNTING: release evidence

**Status:** Proposed / NotRun. Not an executable workflow.

## Required release record

Expected provider fixtures, actual execution marker and explicit skip reason.

## Pass or block

A provider test skipped because fixture is unconfigured remains NotRun or Blocked; no inheritance from a green job summary.

The test or provider owner supplies the observation; the release reviewer checks policy and exact candidate bindings independently. Stage and production promotion remain distinct. Required Blocked, NotRun, Failed or missing evidence never qualifies. Do not expose credential material or live customer fixtures.

## Repository context

[ci-main.yml](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/.github/workflows/ci-main.yml) (blob `2eb54441c96cbe2806419e20522654f15f862eb8`). See [source observations](../BATCH-028-SOURCE-EVIDENCE.md) for observed limits.
