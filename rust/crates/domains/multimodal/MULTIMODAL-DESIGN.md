Worked for 40s

### Vimbai Multimodal and OCR+

### Comprehensive system design specification

Repository: [Benwellonedge28/Vimbai](https://github.com/Benwellonedge28/Vimbai?utm_source=chatgpt.com)

Inspected commit: `461947fda30397864fff08de38afe3f9a46d7907`

Design objective: Universal, sovereign, offline-first, secure, extensible multimodal information capture, recognition, streaming, interaction and financial evidence processing.

Target design readiness: D4, subject to repository reconciliation and verification.

### Part I — Repository discovery

### 1\. Existing architectural foundation

I accessed the actual Vimbai repository through the Mukandara Repository Manager and read the Rust workspace manifest.

An important finding is that Vimbai already has a multimodal crate registered in its Rust workspace.

Its registered location is:

```text
Vimbai/
└── rust/
    └── crates/
        └── domains/
            └── multimodal/
```

Therefore:

* We must extend the existing multimodal crate.

* We must not create a competing OCR crate unnecessarily.

* OCR+ should become an independently maintainable recognition subsystem within multimodal.

* Existing infrastructure must be reused rather than duplicated.

* Adding a modality, book, recognition provider, language, device or migration source must not require rewriting the entire system.

The [existing workspace manifest](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/rust/Cargo.toml?utm_source=chatgpt.com) also registers accounting, security, workflow, automation, data, documents, integrations, events, offline synchronisation, access control and ledger components.

Their registration establishes their architectural presence, but does not establish that every required capability is implemented.

The [repository engineering constitution](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/AGENTS.md?utm_source=chatgpt.com) explicitly requires repository discovery before normative specification writing, clear ownership boundaries, financial correctness, technological independence and evidence-based verification.

### 2\. Verified existing crate structure

The recursive directory inspection returned the following actual structure:

```text
rust/crates/domains/multimodal/
├── Cargo.toml
└── src/
    ├── capture.rs
    └── lib.rs
```

| Existing file  | Size         |
| -------------- | ------------ |
| Cargo.toml     | 390 bytes    |
| src/lib.rs     | 485 bytes    |
| src/capture.rs | 22,954 bytes |

The existing `capture.rs` is substantial enough that it must be examined before proposing its decomposition or replacement. Existing public interfaces and behaviour must be preserved unless an approved architectural decision explicitly changes them.

### 3\. Existing implementation findings

The actual crate manifest declares:

```toml
[package]
name = "vimbai_service_multimodal"
version = "0.1.0"
edition = "2021"
description = "Vimbai multimodal capture pipeline: the records a Book's inbox holds and the corrections made to them"
license = "MIT"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
vimbai_common = { path = "../../common" }
vimbai_store = { path = "../../adapters/database" }
```

The existing `lib.rs` forbids unsafe Rust and exposes the `capture` module.

The inspected portions of [capture.rs](https://github.com/Benwellonedge28/Vimbai/blob/461947fda30397864fff08de38afe3f9a46d7907/rust/crates/domains/multimodal/src/capture.rs?utm_source=chatgpt.com) establish the following:

| Capability                          | Current finding                                                      |
| ----------------------------------- | -------------------------------------------------------------------- |
| Capture records                     | Exists                                                               |
| Book-scoped capture storage         | Exists                                                               |
| Correction records                  | Exists                                                               |
| Inbox views                         | Exists                                                               |
| Capture status tracking             | Exists                                                               |
| Suggested journal entries           | Exists                                                               |
| Idempotent organization of captures | Exists at the inspected function level                               |
| Database abstraction                | Uses Graph, Records and BookScope                                    |
| Safe Rust enforcement               | Exists                                                               |
| OCR recognition engine              | Not implemented in the existing capture module                       |
| Audio recognition engine            | Not implemented in the existing capture module                       |
| Background recognition              | Existing module explicitly states that it does not queue recognition |
| Streaming recognition               | Not established                                                      |
| Multimodal fusion                   | Not established                                                      |
| Historical migration                | Not established                                                      |

The source explicitly acknowledges that the existing capture service records incoming information but does not itself read documents, recognise recordings or call recognition models.

This is the fundamental gap that the expanded multimodal and OCR+ design must address.

### 4\. Existing contracts that must be preserved

The current implementation defines five input types:

```text
document
audio
image
text
video
```

Seven capture states:

```text
received
processing
ai_extracted
review_pending
user_corrected
completed
failed
```

Three inbox views:

```text
incomplete
organized
all
```

Existing interfaces observed in the source include:

```text
GET  /tasks/{id}
PUT  /tasks/{id}
POST /inbox/{id}/organize
```

Existing storage record types include:

```text
MultimodalCapture
CaptureCorrection
```

The expanded design must preserve compatibility with these contracts.

In particular, the existing `ai_extracted` status should remain available for legacy consumers, while the new internal representation should support provider-neutral recognition states. Recognition must not imply that AI was necessarily used.

### 5\. Existing limitations requiring reconciliation

| Existing limitation                   | Proposed resolution                                                |
| ------------------------------------- | ------------------------------------------------------------------ |
| Five fixed input types                | Extensible modality registry with legacy compatibility             |
| Seven fixed states                    | Versioned internal state machine and legacy status projection      |
| Inbox pagination clamped to 1–500     | Configurable resource-aware pagination with compatibility handling |
| Untyped JSON payloads                 | Typed internal contracts and JSON boundary adapters                |
| No recognition execution              | Durable recognition jobs and provider orchestration                |
| Direct capture state updates          | Authorised state transitions and concurrency controls              |
| Suggested entry shape check           | Full accounting validation through authoritative components        |
| Capture completion and ledger linkage | Verified atomic or recoverable application-level coordination      |

The actual application-level posting path still requires inspection before any end-to-end atomicity guarantee can be made.

Additional source inspection confirms that the existing inbox summary reads a maximum of 500 records, corrections are stored separately from capture updates, and callers can supply several capture fields directly. These behaviours require particular attention to scalability, authorisation and transactional consistency.

### Part II — Institutional purpose and scope

### 6\. Purpose

Vimbai Multimodal and OCR+ shall provide a universal information perception, capture, recognition, interpretation-support and interaction infrastructure for Vimbai.

It shall enable Vimbai to:

* Observe authorised information sources.

* Capture physical and digital information.

* Recognise information across multiple modalities.

* Process continuous information streams.

* Reconstruct damaged and incomplete documents.

* Correlate independent observations.

* Represent information through common semantic contracts.

* Preserve original financial evidence.

* Support financial reasoning.

* Facilitate historical migration.

* Enable accessible multimodal interaction.

* Support independently verifiable financial workflows.

The infrastructure shall serve every applicable Vimbai Book without requiring a separate multimodal implementation for each Book.

### 7\. Meaning of OCR+

OCR+ shall represent recognition capabilities beyond conventional optical character recognition.

| Capability                 | Responsibility                                        |
| -------------------------- | ----------------------------------------------------- |
| OCR                        | Printed text recognition                              |
| ICR                        | Handwritten character recognition                     |
| IWR                        | Handwritten word recognition                          |
| OMR                        | Optical mark recognition                              |
| MICR                       | Magnetic-ink recognition through compatible equipment |
| HTR                        | Handwritten text recognition                          |
| Layout recognition         | Document structure interpretation                     |
| Table recognition          | Rows, columns and cell relationships                  |
| Formula recognition        | Mathematical expressions                              |
| Barcode recognition        | Encoded product and asset identifiers                 |
| QR recognition             | Machine-readable information                          |
| Signature analysis         | Signature-related observations and risk indicators    |
| Document reconstruction    | Recover readable structure from imperfect documents   |
| Financial field extraction | Amounts, currencies, dates and references             |
| Semantic extraction        | Represent recognised information by meaning           |
| Continuous OCR             | Incremental recognition from live streams             |

OCR+ shall remain a subsystem of the existing multimodal crate.

### 8\. Universal operating environments

The design shall accommodate:

* Personal and Household Books.

* Sole traders and informal businesses.

* Small, medium and large enterprises.

* Manufacturing and industrial operations.

* Agricultural operations.

* Financial institutions.

* Nonprofit organisations.

* Government departments.

* International organisations.

* Distributed and multinational organisations.

* Independent self-hosted deployments.

* Devices with limited electricity, memory and processing capacity.

No central cloud service shall be mandatory for fundamental local capture and recognition.

### Part III — Architectural boundaries

### 9\. System architecture

Camera

Audio

Documents

Sensors

Databases

Video

Vimbai Multimodal

Capture · Streaming · OCR+ · Recognition · Fusion

Semantic and evidence contracts

Observations · Relationships · Provenance · Uncertainty

Intelligence

Reasoning and interpretation

Migration

Historical data transformation

Application and accounting

Authorisation · Validation · Financial recognition

Existing ledger infrastructure

Atomic, durable and authoritative financial records

Security, tenancy, storage, documents, events, audit and synchronisation provide cross-cutting infrastructure.

### 10\. Responsibility ownership

| Responsibility               | Architectural owner                             |
| ---------------------------- | ----------------------------------------------- |
| Physical and digital capture | Multimodal                                      |
| OCR+                         | Multimodal                                      |
| Speech recognition           | Multimodal                                      |
| Visual recognition           | Multimodal                                      |
| Multimodal fusion            | Multimodal                                      |
| Recognition confidence       | Multimodal                                      |
| Financial reasoning          | Intelligence-related components                 |
| Financial classification     | Accounting and applicable domains               |
| Migration coordination       | Application/data migration infrastructure       |
| Document persistence         | Existing documents and storage infrastructure   |
| Authentication               | Existing identity infrastructure                |
| Authorisation                | Existing security, RBAC and ABAC infrastructure |
| Financial posting            | Existing application and ledger services        |
| Synchronisation              | Existing offline-sync infrastructure            |
| Event distribution           | Existing events infrastructure                  |
| Audit                        | Existing audit infrastructure                   |
| Workflow execution           | Existing workflow and automation infrastructure |

The exact integration contracts for these existing components must be verified against their source files before implementation.

### 11\. Prohibited architectural duplication

Multimodal shall not create:

* A competing ledger.

* A separate accounting engine.

* A competing authentication system.

* An independent organisation hierarchy.

* A second general-purpose database abstraction.

* A competing financial workflow engine.

* A duplicate document storage system.

* A separate synchronisation authority.

* Book-specific copies of recognition algorithms.

Specialised multimodal adapters may consume these existing capabilities through approved contracts.

### Part IV — Comprehensive proposed directory architecture

### 12\. Root crate structure

All paths from this section onward are proposed additions or refactorings within the verified existing crate, not claims that these files currently exist.

```text
rust/crates/domains/multimodal/
├── Cargo.toml
├── README.md
├── AGENTS.md
├── src/
│   ├── lib.rs
│   ├── capture.rs
│   ├── core/
│   ├── contracts/
│   ├── configuration/
│   ├── capabilities/
│   ├── sources/
│   ├── modalities/
│   ├── ingestion/
│   ├── streaming/
│   ├── preprocessing/
│   ├── recognition/
│   ├── reconstruction/
│   ├── perception/
│   ├── extraction/
│   ├── normalisation/
│   ├── representation/
│   ├── fusion/
│   ├── semantics/
│   ├── context/
│   ├── uncertainty/
│   ├── verification/
│   ├── correction/
│   ├── evidence/
│   ├── provenance/
│   ├── quality/
│   ├── interaction/
│   ├── output/
│   ├── search/
│   ├── collaboration/
│   ├── localisation/
│   ├── accessibility/
│   ├── migration/
│   ├── orchestration/
│   ├── providers/
│   ├── extensions/
│   ├── interoperability/
│   ├── concurrency/
│   ├── resource_management/
│   ├── edge/
│   ├── distributed/
│   ├── security/
│   ├── privacy/
│   ├── resilience/
│   ├── persistence/
│   ├── observability/
│   ├── lifecycle/
│   └── compatibility/
├── tests/
├── benches/
├── fuzz/
├── fixtures/
├── schemas/
├── examples/
└── docs/
```

The existing `capture.rs` shall initially remain as the compatibility façade. It must not be deleted or replaced before all its consumers and contracts are reconciled.

Every proposed module directory shall contain a `mod.rs` defining its module boundary, unless the repository's approved module convention specifies otherwise.

### 13\. Core infrastructure

```text
src/core/
├── mod.rs
├── identifiers.rs
├── errors.rs
├── result.rs
├── versions.rs
├── timestamps.rs
├── cancellation.rs
├── execution_context.rs
├── processing_context.rs
├── invariants.rs
└── types/
    ├── mod.rs
    ├── observation.rs
    ├── measurement.rs
    ├── confidence.rs
    ├── region.rs
    ├── coordinates.rs
    ├── duration.rs
    ├── quantity.rs
    ├── reference.rs
    └── relationship.rs
```

Core shall define modality-independent types and invariants. Existing common identifiers, monetary types, timestamps and error contracts must be reused where appropriate.

### 14\. Machine-readable contracts

```text
src/contracts/
├── mod.rs
├── capture.rs
├── recognition.rs
├── modality.rs
├── observation.rs
├── streaming.rs
├── provider.rs
├── evidence.rs
├── provenance.rs
├── confidence.rs
├── correction.rs
├── interaction.rs
├── migration.rs
├── security.rs
├── privacy.rs
├── resources.rs
├── compatibility.rs
├── lifecycle.rs
└── schemas/
    ├── mod.rs
    ├── validation.rs
    ├── versioning.rs
    ├── evolution.rs
    └── negotiation.rs
```

Every provider and extension shall declare its supported inputs, outputs, capabilities, resource requirements, privacy behaviour, security requirements, failure characteristics and compatibility versions.

### 15\. Configuration and capabilities

```text
src/configuration/
├── mod.rs
├── defaults.rs
├── policies.rs
├── validation.rs
├── resolution.rs
├── profiles.rs
└── scopes/
    ├── mod.rs
    ├── deployment.rs
    ├── organisation.rs
    ├── book.rs
    ├── device.rs
    └── session.rs

src/capabilities/
├── mod.rs
├── registry.rs
├── descriptor.rs
├── discovery.rs
├── negotiation.rs
├── availability.rs
├── selection.rs
├── substitution.rs
├── dependencies.rs
└── compatibility.rs
```

Capabilities shall be discovered dynamically from authorised providers and deployment conditions.

Configuration must not contain arbitrary universal scalability ceilings. Security limits, protocol bounds and resource budgets must remain explicit, enforceable and justified.

### Part V — Universal capture and modalities

### 16\. Source adapters

```text
src/sources/
├── mod.rs
├── registry.rs
├── descriptor.rs
├── discovery.rs
├── permissions.rs
├── camera/
│   ├── mod.rs
│   ├── capture.rs
│   ├── frames.rs
│   ├── focus.rs
│   ├── exposure.rs
│   └── lifecycle.rs
├── scanner/
│   ├── mod.rs
│   ├── flatbed.rs
│   ├── feeder.rs
│   ├── book_scanner.rs
│   └── duplex.rs
├── microphone/
│   ├── mod.rs
│   ├── recording.rs
│   ├── samples.rs
│   └── device.rs
├── screen/
│   ├── mod.rs
│   ├── capture.rs
│   ├── regions.rs
│   └── consent.rs
├── filesystem/
│   ├── mod.rs
│   ├── files.rs
│   ├── directories.rs
│   └── manifests.rs
├── network/
│   ├── mod.rs
│   ├── authenticated_source.rs
│   ├── transport.rs
│   └── reconnect.rs
├── sensors/
│   ├── mod.rs
│   ├── discovery.rs
│   ├── calibration.rs
│   ├── measurements.rs
│   └── telemetry.rs
├── radio_frequency/
│   ├── mod.rs
│   ├── nfc.rs
│   └── rfid.rs
├── databases/
│   ├── mod.rs
│   ├── snapshots.rs
│   └── records.rs
└── manual/
    ├── mod.rs
    ├── text.rs
    └── structured.rs
```

Source adapters shall not grant themselves permissions. Device access shall require appropriate platform and Vimbai authorisation.

### 17\. Supported modalities

```text
src/modalities/
├── mod.rs
├── registry.rs
├── text/
│   ├── mod.rs
│   ├── encoding.rs
│   ├── segmentation.rs
│   └── structure.rs
├── image/
│   ├── mod.rs
│   ├── pixels.rs
│   ├── colour.rs
│   └── metadata.rs
├── video/
│   ├── mod.rs
│   ├── frames.rs
│   ├── timestamps.rs
│   └── sequences.rs
├── audio/
│   ├── mod.rs
│   ├── samples.rs
│   ├── channels.rs
│   └── signals.rs
├── speech/
├── handwriting/
├── documents/
├── structured_data/
├── mathematical/
├── sensors/
├── telemetry/
├── spatial/
├── temporal/
├── geospatial/
├── radio_frequency/
├── tactile/
├── depth/
├── thermal/
└── custom/
```

Each modality shall independently own its representation, validation, normalisation and specialised capability contracts.

New modalities shall be registered through extensions rather than added to a permanently closed global enumeration.

### 18\. Ingestion

```text
src/ingestion/
├── mod.rs
├── dispatcher.rs
├── admission.rs
├── validation.rs
├── deduplication.rs
├── idempotency.rs
├── realtime/
│   ├── mod.rs
│   ├── admission.rs
│   └── dispatch.rs
├── batch/
│   ├── mod.rs
│   ├── manifest.rs
│   ├── iterator.rs
│   └── progress.rs
├── offline/
│   ├── mod.rs
│   ├── queue.rs
│   └── recovery.rs
└── distributed/
    ├── mod.rs
    ├── partitioning.rs
    └── coordination.rs
```

Ingestion shall support individual records, large documents, continuous streams and distributed workloads without requiring all source information to be loaded into memory simultaneously.

### Part VI — Streaming infrastructure

### 19\. Comprehensive streaming architecture

```text
src/streaming/
├── mod.rs
├── manager.rs
├── registry.rs
├── contracts.rs
├── sessions/
│   ├── mod.rs
│   ├── identity.rs
│   ├── state.rs
│   ├── lifecycle.rs
│   ├── permissions.rs
│   └── cancellation.rs
├── transport/
│   ├── mod.rs
│   ├── local.rs
│   ├── remote.rs
│   └── reconnect.rs
├── multiplexing/
│   ├── mod.rs
│   ├── multiplexer.rs
│   ├── demultiplexer.rs
│   └── routing.rs
├── buffering/
│   ├── mod.rs
│   ├── memory.rs
│   ├── durable.rs
│   ├── spillover.rs
│   └── ownership.rs
├── scheduling/
│   ├── mod.rs
│   ├── priorities.rs
│   ├── fairness.rs
│   ├── deadlines.rs
│   └── admission.rs
├── backpressure/
│   ├── mod.rs
│   ├── demand.rs
│   ├── throttling.rs
│   ├── congestion.rs
│   └── overflow.rs
├── frames/
│   ├── mod.rs
│   ├── selection.rs
│   ├── sampling.rs
│   ├── tracking.rs
│   ├── deduplication.rs
│   └── quality.rs
├── synchronisation/
│   ├── mod.rs
│   ├── clocks.rs
│   ├── alignment.rs
│   ├── ordering.rs
│   ├── watermarks.rs
│   └── late_events.rs
├── incremental/
│   ├── mod.rs
│   ├── recognition.rs
│   ├── extraction.rs
│   ├── changes.rs
│   ├── merging.rs
│   └── correction.rs
├── checkpoints/
│   ├── mod.rs
│   ├── cursor.rs
│   ├── persistence.rs
│   └── restoration.rs
├── replay/
│   ├── mod.rs
│   ├── history.rs
│   └── reproduction.rs
├── duplex/
│   ├── mod.rs
│   ├── input.rs
│   ├── output.rs
│   ├── interruption.rs
│   └── coordination.rs
└── recovery/
    ├── mod.rs
    ├── retry.rs
    ├── resume.rs
    └── reconciliation.rs
```

### 20\. Streaming guarantees

The streaming subsystem shall support simultaneous camera, microphone, document, sensor and structured-data streams.

Required behaviours include:

* Adaptive frame rates and sampling.

* Independent stream cancellation.

* Out-of-order information handling.

* Late-arriving evidence.

* Duplicate frame elimination.

* Timestamp alignment.

* Resource-aware scheduling.

* Durable processing checkpoints.

* Resumable document processing.

* Independent stream failure isolation.

* Explicit data-loss and overflow policies.

* Full-duplex interaction.

* Local and authorised distributed processing.

Ephemeral preview frames may be dropped according to policy. Financial evidence already accepted for durable processing must not be silently discarded.

### 21\. Continuous OCR processing

Live camera frames

Continuous authorised input

Quality assessment

Select readable frames and detect document boundaries

Incremental OCR+

Recognise changed regions

Multi-frame consensus

Compare observations and retain alternatives

Field extraction

Identify dates, amounts, items and references

Stable recognition result

Versioned evidence-backed observations

Financial review

Validate and authorise through existing application services

Continuous recognition shall never imply continuous unauthorised financial posting.

### Part VII — OCR+ recognition architecture

### 22\. Recognition root

```text
src/recognition/
├── mod.rs
├── engine.rs
├── registry.rs
├── dispatcher.rs
├── contracts.rs
├── results.rs
├── ocr/
├── handwriting/
├── speech/
├── objects/
├── barcode/
├── qr/
├── omr/
├── micr/
├── signatures/
├── mathematical/
├── signals/
└── custom/
```

### 23\. OCR+ subsystem

```text
src/recognition/ocr/
├── mod.rs
├── engine/
│   ├── mod.rs
│   ├── interface.rs
│   ├── execution.rs
│   ├── selection.rs
│   ├── fallback.rs
│   └── lifecycle.rs
├── detection/
│   ├── mod.rs
│   ├── text_regions.rs
│   ├── boundaries.rs
│   ├── orientation.rs
│   └── reading_order.rs
├── segmentation/
│   ├── mod.rs
│   ├── pages.rs
│   ├── paragraphs.rs
│   ├── lines.rs
│   ├── words.rs
│   ├── characters.rs
│   └── connected_components.rs
├── characters/
│   ├── mod.rs
│   ├── glyphs.rs
│   ├── features.rs
│   ├── classification.rs
│   ├── alternatives.rs
│   └── ambiguity.rs
├── words/
│   ├── mod.rs
│   ├── recognition.rs
│   ├── dictionaries.rs
│   ├── vocabulary.rs
│   └── contextual_matching.rs
├── numbers/
│   ├── mod.rs
│   ├── digits.rs
│   ├── decimal_separators.rs
│   ├── grouping.rs
│   ├── negative_values.rs
│   ├── fractions.rs
│   └── financial_amounts.rs
├── languages/
│   ├── mod.rs
│   ├── detection.rs
│   ├── scripts.rs
│   ├── packs.rs
│   ├── mixed_language.rs
│   └── bidirectional_text.rs
├── layout/
│   ├── mod.rs
│   ├── headings.rs
│   ├── paragraphs.rs
│   ├── columns.rs
│   ├── footnotes.rs
│   ├── headers.rs
│   ├── forms.rs
│   └── relationships.rs
├── tables/
│   ├── mod.rs
│   ├── detection.rs
│   ├── rows.rs
│   ├── columns.rs
│   ├── cells.rs
│   ├── merged_cells.rs
│   ├── borders.rs
│   ├── alignment.rs
│   └── reconstruction.rs
├── confidence/
│   ├── mod.rs
│   ├── character.rs
│   ├── word.rs
│   ├── field.rs
│   ├── document.rs
│   └── calibration.rs
├── correction/
│   ├── mod.rs
│   ├── candidates.rs
│   ├── dictionary.rs
│   ├── contextual.rs
│   ├── feedback.rs
│   └── history.rs
├── streaming/
│   ├── mod.rs
│   ├── incremental.rs
│   ├── region_tracking.rs
│   ├── consensus.rs
│   └── stabilisation.rs
├── providers/
│   ├── mod.rs
│   ├── native.rs
│   ├── classical.rs
│   ├── template.rs
│   ├── local_model.rs
│   └── external_adapter.rs
└── validation/
    ├── mod.rs
    ├── structure.rs
    ├── consistency.rs
    ├── completeness.rs
    └── evidence_alignment.rs
```

### 24\. Recognition provider strategy

| Provider approach       | Purpose                                        |
| ----------------------- | ---------------------------------------------- |
| Native Safe Rust        | Long-term sovereign recognition infrastructure |
| Classical recognition   | Pattern-based processing                       |
| Template recognition    | Known document structures                      |
| Statistical recognition | Candidate scoring and classification           |
| Local machine learning  | Improved handwriting and complex recognition   |
| Platform providers      | Optional device-native recognition             |
| External engines        | Optional isolated interoperability             |

Tesseract, PaddleOCR, Apple Vision and Google ML Kit may be evaluated as optional providers.

They shall not become mandatory dependencies of the multimodal core. Providers containing native or unsafe implementation code require separate security and dependency review.

### 25\. Handwriting recognition

```text
src/recognition/handwriting/
├── mod.rs
├── engine.rs
├── detection.rs
├── strokes.rs
├── segmentation.rs
├── cursive.rs
├── printed_handwriting.rs
├── characters.rs
├── words.rs
├── numbers.rs
├── mixed_print.rs
├── dictionaries.rs
├── confidence.rs
├── adaptation.rs
└── validation.rs
```

This subsystem shall support handwritten cashbooks, journals, ledgers, invoices, notebooks and informal records.

Uncertain handwriting shall remain explicitly uncertain. Financial values must not be invented to compensate for unreadable writing.

### 26\. Speech and audio recognition

```text
src/recognition/speech/
├── mod.rs
├── engine.rs
├── activity_detection.rs
├── segmentation.rs
├── transcription.rs
├── language_detection.rs
├── timestamps.rs
├── punctuation.rs
├── financial_vocabulary.rs
├── number_recognition.rs
├── streaming.rs
├── alternatives.rs
├── confidence.rs
└── providers/
```

Speech recognition shall support spoken financial descriptions, commands, corrections and continuous interaction.

Recognised speech must not automatically establish the speaker's identity or authority.

### 27\. Other recognition capabilities

```text
src/recognition/
├── objects/
│   ├── mod.rs
│   ├── detection.rs
│   ├── classification.rs
│   ├── tracking.rs
│   ├── counting.rs
│   └── identification.rs
├── barcode/
│   ├── mod.rs
│   ├── detection.rs
│   ├── decoding.rs
│   ├── formats.rs
│   └── validation.rs
├── qr/
│   ├── mod.rs
│   ├── detection.rs
│   ├── decoding.rs
│   └── payload_validation.rs
├── omr/
│   ├── mod.rs
│   ├── forms.rs
│   ├── marks.rs
│   └── checkboxes.rs
├── micr/
│   ├── mod.rs
│   ├── device_input.rs
│   └── decoding.rs
├── signatures/
│   ├── mod.rs
│   ├── detection.rs
│   ├── comparison.rs
│   └── uncertainty.rs
├── mathematical/
│   ├── mod.rs
│   ├── symbols.rs
│   ├── expressions.rs
│   └── structure.rs
└── signals/
    ├── mod.rs
    ├── filtering.rs
    ├── measurements.rs
    ├── patterns.rs
    └── anomalies.rs
```

### Part VIII — Preprocessing and reconstruction

### 28\. Universal preprocessing

```text
src/preprocessing/
├── mod.rs
├── pipeline.rs
├── image/
│   ├── mod.rs
│   ├── cropping.rs
│   ├── rotation.rs
│   ├── deskew.rs
│   ├── perspective.rs
│   ├── dewarping.rs
│   ├── denoising.rs
│   ├── contrast.rs
│   ├── illumination.rs
│   ├── binarisation.rs
│   ├── sharpening.rs
│   ├── shadows.rs
│   ├── reflections.rs
│   └── compression.rs
├── audio/
│   ├── mod.rs
│   ├── resampling.rs
│   ├── noise_reduction.rs
│   ├── normalisation.rs
│   └── channel_processing.rs
├── video/
│   ├── mod.rs
│   ├── stabilisation.rs
│   ├── frame_selection.rs
│   └── motion.rs
├── documents/
│   ├── mod.rs
│   ├── page_detection.rs
│   ├── separation.rs
│   └── orientation.rs
└── sensors/
    ├── mod.rs
    ├── calibration.rs
    ├── filtering.rs
    └── synchronisation.rs
```

Original evidence must remain distinguishable from every transformed representation.

### 29\. Document reconstruction

```text
src/reconstruction/
├── mod.rs
├── documents/
│   ├── mod.rs
│   ├── fragments.rs
│   ├── stitching.rs
│   ├── page_order.rs
│   ├── missing_regions.rs
│   ├── damaged_regions.rs
│   └── overlapping_pages.rs
├── physical_books/
│   ├── mod.rs
│   ├── page_boundaries.rs
│   ├── spine_detection.rs
│   ├── curvature.rs
│   ├── page_turns.rs
│   ├── double_pages.rs
│   └── page_sequence.rs
├── tables/
│   ├── mod.rs
│   ├── continuation.rs
│   ├── merged_cells.rs
│   └── cross_page.rs
└── consensus/
    ├── mod.rs
    ├── observations.rs
    ├── alternatives.rs
    └── conflict_resolution.rs
```

The subsystem shall support torn, faded, folded, curved, partially obscured and multi-page documents.

Reconstruction must never present estimated or generated missing information as original evidence.

### Part IX — Perception, extraction and semantic representation

### 30\. Spatial and temporal perception

```text
src/perception/
├── mod.rs
├── spatial/
│   ├── mod.rs
│   ├── coordinates.rs
│   ├── regions.rs
│   ├── relationships.rs
│   └── localisation.rs
├── temporal/
│   ├── mod.rs
│   ├── sequences.rs
│   ├── intervals.rs
│   ├── ordering.rs
│   └── correlation.rs
├── objects/
│   ├── mod.rs
│   ├── identity.rs
│   ├── tracking.rs
│   └── movement.rs
├── measurements/
│   ├── mod.rs
│   ├── quantities.rs
│   ├── units.rs
│   ├── dimensions.rs
│   └── calibration.rs
└── active/
    ├── mod.rs
    ├── information_gaps.rs
    ├── evidence_requests.rs
    ├── clarification.rs
    └── feedback.rs
```

Active perception shall allow Vimbai to request a clearer image, missing page, alternative measurement or additional supporting evidence.

### 31\. Financial document extraction

```text
src/extraction/
├── mod.rs
├── engine.rs
├── fields/
│   ├── mod.rs
│   ├── dates.rs
│   ├── currencies.rs
│   ├── amounts.rs
│   ├── quantities.rs
│   ├── references.rs
│   ├── names.rs
│   ├── addresses.rs
│   └── identifiers.rs
├── documents/
│   ├── mod.rs
│   ├── receipts.rs
│   ├── invoices.rs
│   ├── credit_notes.rs
│   ├── debit_notes.rs
│   ├── bank_statements.rs
│   ├── payslips.rs
│   ├── utility_bills.rs
│   ├── tax_documents.rs
│   ├── purchase_orders.rs
│   ├── delivery_notes.rs
│   ├── cheques.rs
│   ├── contracts.rs
│   ├── financial_statements.rs
│   ├── cashbooks.rs
│   ├── journals.rs
│   ├── ledgers.rs
│   ├── trial_balances.rs
│   ├── asset_registers.rs
│   ├── inventory_registers.rs
│   └── custom.rs
├── relationships/
│   ├── mod.rs
│   ├── key_value.rs
│   ├── line_items.rs
│   ├── totals.rs
│   └── references.rs
└── classification/
    ├── mod.rs
    ├── document_type.rs
    ├── structure.rs
    └── alternatives.rs
```

Financial extraction shall produce observations and candidate interpretations, not authoritative journal entries.

### 32\. Normalisation

```text
src/normalisation/
├── mod.rs
├── unicode.rs
├── text.rs
├── numbers.rs
├── decimal.rs
├── currencies.rs
├── dates.rs
├── calendars.rs
├── units.rs
├── identifiers.rs
├── coordinates.rs
├── timestamps.rs
└── canonical.rs
```

Monetary values shall use the existing approved exact monetary representation. Binary floating-point arithmetic must not be used for authoritative financial amounts.

Original recognised values shall be preserved alongside normalised representations.

### 33\. Universal semantic representation

```text
src/representation/
├── mod.rs
├── observation.rs
├── entity.rs
├── attribute.rs
├── relationship.rs
├── measurement.rs
├── alternatives.rs
├── evidence_reference.rs
├── event_candidate.rs
├── revisions.rs
└── serialization.rs

src/semantics/
├── mod.rs
├── ontology/
│   ├── mod.rs
│   ├── concepts.rs
│   ├── relationships.rs
│   └── vocabulary.rs
├── grammar/
│   ├── mod.rs
│   ├── document.rs
│   ├── fields.rs
│   └── patterns.rs
├── constraints/
│   ├── mod.rs
│   ├── structure.rs
│   ├── consistency.rs
│   └── resolution.rs
└── transformations/
    ├── mod.rs
    ├── mapping.rs
    └── compatibility.rs
```

### Illustrative observation contract

```json
{
  "schema_version": "1",
  "observation_id": "observation-identifier",
  "capture_id": "capture-identifier",
  "modality": "image",
  "semantic_type": "financial.amount",
  "raw_value": "$1,250.50",
  "normalised_value": {
    "amount": "1250.50",
    "currency": "USD"
  },
  "confidence": {
    "value": "0.98",
    "calibration_reference": "provider-profile"
  },
  "verification_state": "unverified",
  "evidence": {
    "document_reference": "document-identifier",
    "page": 1,
    "region_reference": "region-identifier"
  }
}
```

This is a proposed contract, not an existing repository schema.

### Part X — Multimodal fusion and contextual intelligence

### 34\. Fusion architecture

```text
src/fusion/
├── mod.rs
├── engine.rs
├── early/
│   ├── mod.rs
│   └── features.rs
├── late/
│   ├── mod.rs
│   └── observations.rs
├── hybrid/
│   ├── mod.rs
│   └── coordination.rs
├── alignment/
│   ├── mod.rs
│   ├── temporal.rs
│   ├── spatial.rs
│   └── semantic.rs
├── correlation/
│   ├── mod.rs
│   ├── entities.rs
│   ├── events.rs
│   └── documents.rs
├── association/
│   ├── mod.rs
│   ├── candidates.rs
│   └── relationships.rs
├── consensus/
│   ├── mod.rs
│   ├── agreement.rs
│   └── aggregation.rs
└── conflicts/
    ├── mod.rs
    ├── detection.rs
    ├── alternatives.rs
    └── resolution.rs
```

### 35\. Cross-modal use cases

| Combined modalities               | Result                                   |
| --------------------------------- | ---------------------------------------- |
| Camera + speech                   | Scan a receipt while giving instructions |
| Invoice + bank statement          | Payment reconciliation proposal          |
| Camera + weight sensor            | Goods receipt verification               |
| Video + barcode                   | Continuous inventory counting            |
| Contract + documents              | Supporting contractual evidence          |
| Telemetry + inventory             | Production cost observations             |
| Location + fuel records           | Transportation cost analysis inputs      |
| Satellite imagery + asset records | Land and asset observations              |
| Physical ledger + spreadsheet     | Historical migration reconciliation      |

### 36\. Context management

```text
src/context/
├── mod.rs
├── session.rs
├── book.rs
├── organisation.rs
├── device.rs
├── language.rs
├── workflow.rs
├── jurisdiction.rs
├── historical.rs
├── relationships.rs
└── resolution.rs
```

Context must always be derived from authorised application state. Recognised text or spoken instructions must not be permitted to override the authenticated Book or organisation boundary.

### 37\. Intelligence integration

The multimodal subsystem shall provide evidence-backed inputs to applicable intelligence and domain components for:

* Deductive and inductive reasoning.

* Abductive hypotheses.

* Spatial and temporal reasoning.

* Mathematical and constraint reasoning.

* Graph-based relationships.

* Probabilistic uncertainty.

* Economic event recognition.

* Financial knowledge graphs.

* Digital twins.

* Forecasting.

* Counterfactual simulation.

* Decision support.

* Planning.

These capabilities shall not all be implemented inside multimodal. Multimodal shall provide the perception, representation and evidence contracts required by their authoritative owners.

Simulations and forecasts must remain separate from committed financial facts.

### Part XI — Uncertainty, verification and correction

### 38\. Uncertainty infrastructure

```text
src/uncertainty/
├── mod.rs
├── confidence.rs
├── calibration.rs
├── alternatives.rs
├── contradictions.rs
├── assumptions.rs
├── missing_information.rs
├── propagation.rs
└── thresholds.rs

src/verification/
├── mod.rs
├── completeness.rs
├── consistency.rs
├── arithmetic.rs
├── currency.rs
├── dates.rs
├── duplicates.rs
├── cross_document.rs
├── independent_evidence.rs
└── review_requirements.rs
```

### 39\. Information states

| State        | Meaning                                    |
| ------------ | ------------------------------------------ |
| Observed     | Directly captured information              |
| Recognised   | Produced by a recognition provider         |
| Inferred     | Derived from other information             |
| Estimated    | Dependent on assumptions                   |
| Unverified   | Verification incomplete                    |
| Contradicted | Conflicting evidence exists                |
| Verified     | Applicable evidence requirements satisfied |
| Authorised   | Approved through applicable authority      |
| Recorded     | Committed to authoritative storage         |
| Disputed     | Formally challenged                        |

Recognition confidence shall not be treated as financial authorisation.

### 40\. Correction architecture

```text
src/correction/
├── mod.rs
├── request.rs
├── validation.rs
├── application.rs
├── revisions.rs
├── history.rs
├── feedback.rs
├── conflict_detection.rs
├── concurrency.rs
└── learning/
    ├── mod.rs
    ├── approved_dictionary.rs
    ├── supplier_profiles.rs
    ├── document_templates.rs
    └── feedback_isolation.rs
```

Corrections shall preserve original observations, corrected values, actor identity, reasons, timestamps and applicable evidence references.

User corrections may improve future recognition through authorised dictionaries and profiles. Cross-organisation learning shall never occur implicitly.

Corrections to evidence associated with posted transactions must initiate an authorised accounting correction workflow rather than silently changing historical financial facts.

### Part XII — Evidence and provenance

### 41\. Evidence architecture

```text
src/evidence/
├── mod.rs
├── references.rs
├── original.rs
├── derived.rs
├── regions.rs
├── integrity.rs
├── manifests.rs
├── retention.rs
├── redaction.rs
├── chain_of_custody.rs
└── replay/
    ├── mod.rs
    ├── reconstruction.rs
    ├── reproducibility.rs
    └── comparison.rs

src/provenance/
├── mod.rs
├── source.rs
├── device.rs
├── provider.rs
├── model.rs
├── configuration.rs
├── transformations.rs
├── timestamps.rs
├── signatures.rs
└── verification.rs
```

### 42\. Required evidence metadata

Every material recognised financial field shall be traceable, where available, to:

* Original document or stream segment.

* Cryptographic digest.

* Page, region or timestamp.

* Recognition provider and version.

* Language and recognition profile.

* Processing configuration.

* Alternative recognised values.

* Confidence information.

* Correction history.

* Verification history.

* Authorisation record.

* Resulting financial transaction.

Cryptographic hashes establish integrity relative to a known digest. They do not independently establish that a source document is genuine or its contents truthful.

### 43\. Historical replay

Vimbai shall support replaying retained evidence with recorded provider versions and configurations.

Where recognition is nondeterministic or historical providers are unavailable, Vimbai shall disclose reproducibility limitations.

Reprocessing shall generate a new revision and must never silently rewrite the ledger.

### Part XIII — Migration from physical books and other systems

### 44\. Migration objectives

Vimbai shall enable users to migrate historical financial records without manually re-entering all available information.

Migration shall support:

* Physical accounting books.

* Handwritten notebooks.

* Receipts and invoices.

* Spreadsheets.

* Accounting software exports.

* Structured databases.

* Supported backups.

* Authorised external APIs.

* Opening balances.

* Full historical records.

* Incremental migration.

* Parallel operation.

* Delta migration.

* Multi-system consolidation.

### 45\. Physical book migration architecture

```text
src/migration/
├── mod.rs
├── contracts.rs
├── source_manifest.rs
├── extraction_bridge.rs
├── physical_books/
│   ├── mod.rs
│   ├── discovery.rs
│   ├── scanning_session.rs
│   ├── page_tracking.rs
│   ├── page_numbering.rs
│   ├── page_turn_detection.rs
│   ├── duplicate_pages.rs
│   ├── missing_pages.rs
│   ├── cross_page_tables.rs
│   ├── handwritten_entries.rs
│   ├── ledger_columns.rs
│   ├── carried_forward.rs
│   └── checkpoints.rs
├── digital_sources/
│   ├── mod.rs
│   ├── documents.rs
│   ├── spreadsheets.rs
│   ├── exports.rs
│   └── legacy_screen.rs
├── historical_extraction/
│   ├── mod.rs
│   ├── accounts.rs
│   ├── transactions.rs
│   ├── balances.rs
│   ├── customers.rs
│   ├── suppliers.rs
│   └── assets.rs
└── handoff/
    ├── mod.rs
    ├── observations.rs
    ├── evidence.rs
    ├── uncertainties.rs
    └── progress.rs
```

This directory shall own multimodal migration support only.

Authoritative migration staging, account mapping, financial transformation, reconciliation and posting shall be coordinated by the appropriate application or data infrastructure. A second migration crate must not be introduced without inspecting existing ownership.

### 46\. Physical book scanning workflow

1

Create migration session

Select target Book, historical period and source type

2

Scan physical pages

Continuous page detection and recognition

3

Reconstruct accounting tables

Identify accounts, columns, balances and transactions

4

Review uncertain entries

Show original handwriting alongside extracted values

5

Map historical accounts

Preserve original account identifiers

6

Reconcile historical records

Check opening balances, movements and closing balances

7

Approve staged migration

Authorised validation and controlled import

Users shall be able to interrupt scanning, close the application, restart their device and resume from durable checkpoints.

### 47\. External accounting systems

Migration adapters should progressively accommodate:

| System             | Proposed migration route                     |
| ------------------ | -------------------------------------------- |
| QuickBooks         | Supported exports and APIs                   |
| Xero               | Supported exports and APIs                   |
| Sage               | Accounting exports                           |
| Pastel             | Supported accounting exports                 |
| SAP                | Enterprise data exports                      |
| Oracle Financials  | Structured financial exports                 |
| Microsoft Dynamics | APIs and exports                             |
| Odoo               | Supported APIs and exports                   |
| ERPNext            | Structured exports                           |
| Tally              | Supported XML and other exports              |
| Excel              | Spreadsheet parsing                          |
| Google Sheets      | Authorised export or integration             |
| Legacy software    | Files, reports and authorised screen capture |
| Custom systems     | Configurable adapters                        |

These are proposed integrations, not verified currently supported providers.

Structured data must be preferred over OCR when it is available and trustworthy.

### 48\. Financial migration safeguards

The migration workflow shall verify:

* Opening and closing balances.

* Transaction counts and completeness.

* Debit and credit equality.

* Account mappings.

* Customer and supplier balances.

* Outstanding invoices.

* Inventory quantities and valuations.

* Asset records.

* Accounting periods.

* Currency precision.

* Tax records.

* Duplicate transactions.

* Historical evidence references.

Matching financial totals alone shall not establish migration correctness.

Missing transactions must never be fabricated to force reconciliation.

### 49\. Bidirectional migration

Vimbai shall support migration into and out of the system through approved export infrastructure.

Users shall retain access to their financial information in documented interoperable formats.

Migration rollback before posting shall discard or recover staged changes. After posting, corrections shall follow the existing ledger's authorised correction procedures.

### Part XIV — Multimodal interaction and UI

### 50\. Interaction architecture

```text
src/interaction/
├── mod.rs
├── sessions/
│   ├── mod.rs
│   ├── state.rs
│   ├── context.rs
│   ├── lifecycle.rs
│   └── continuity.rs
├── commands/
│   ├── mod.rs
│   ├── recognised_intent.rs
│   ├── parameters.rs
│   ├── clarification.rs
│   └── authorisation_handoff.rs
├── duplex/
│   ├── mod.rs
│   ├── coordination.rs
│   ├── interruptions.rs
│   └── modality_switching.rs
├── gestures/
│   ├── mod.rs
│   └── recognition.rs
├── review/
│   ├── mod.rs
│   ├── field_selection.rs
│   ├── alternatives.rs
│   └── evidence_navigation.rs
└── feedback/
    ├── mod.rs
    ├── visual.rs
    ├── audio.rs
    └── haptic.rs
```

### 51\. Output modalities

```text
src/output/
├── mod.rs
├── text/
├── speech/
├── visual/
│   ├── mod.rs
│   ├── overlays.rs
│   ├── bounding_regions.rs
│   ├── annotations.rs
│   └── augmented_reality.rs
├── structured/
├── documents/
├── haptic/
└── machine_readable/
```

The multimodal crate shall provide UI-independent contracts. Actual UI implementation belongs to the appropriate existing frontend components.

### 52\. Book home screen entry point

Consistent with the Book-context approach, the multimodal experience should be entered from the applicable Book's home screen.

Personal Book

### Capture

Scan, speak, type or import information.

Scan document

Live capture

Voice recording

Import files

Migrate records

Capture inbox

Enter information or instructions...

Local processing available when supported

Proposed mobile interface, not an existing implemented screen.

### 53\. Required UI surfaces

| UI surface               | Responsibility                          |
| ------------------------ | --------------------------------------- |
| Capture home             | Modality selection                      |
| Live camera              | Continuous OCR and visual recognition   |
| Voice interaction        | Spoken information and feedback         |
| Document viewer          | Source evidence inspection              |
| Recognition review       | Field-level verification                |
| Correction editor        | Authorised recognition corrections      |
| Capture inbox            | Existing incomplete and organized views |
| Migration centre         | Historical record migration             |
| Migration reconciliation | Compare historical financial records    |
| Stream monitor           | Concurrent stream management            |
| Provider settings        | Recognition provider selection          |
| Privacy controls         | Device access and retention             |
| Evidence viewer          | Source-to-transaction traceability      |
| Enterprise dashboard     | Large-scale processing workloads        |

### 54\. Live recognition interface

Live OCR+

Camera and voice enabled

Historical cashbook

Page 14

3 entries recognised

1 entry requires verification

Turn the page when ready

Review extracted entries

### 55\. UI invariants

The interface shall:

* Clearly identify the active Book.

* Show when cameras and microphones are active.

* Distinguish draft, verified and posted records.

* Show uncertainty and missing information.

* Permit manual corrections.

* Support offline operation.

* Adapt to screen size and device capability.

* Respect subscription and permission policies.

* Avoid overwhelming users with unrelated features.

* Preserve accessibility.

* Never represent an uncommitted proposal as a completed financial transaction.

Personal Basic must not gain paid budgeting or financial analysis through an alternative multimodal entry point.

### Part XV — Search, collaboration and accessibility

### 56\. Multimodal search

```text
src/search/
├── mod.rs
├── query.rs
├── text.rs
├── image.rs
├── speech.rs
├── barcode.rs
├── document.rs
├── spatial.rs
├── temporal.rs
├── evidence.rs
├── similarity.rs
└── authorised_results.rs
```

Users should be able to locate records using text, speech, images, barcodes, document references and supported measurements.

Search must enforce Book and organisation boundaries before returning results.

### 57\. Collaborative perception

```text
src/collaboration/
├── mod.rs
├── sessions.rs
├── participants.rs
├── evidence_contributions.rs
├── revisions.rs
├── concurrent_review.rs
├── conflicts.rs
├── offline_changes.rs
└── synchronisation_bridge.rs
```

Multiple authorised users and devices may contribute observations to the same economic event.

Independent observations must not automatically become independent financial transactions.

### 58\. Localisation and accessibility

```text
src/localisation/
├── mod.rs
├── languages.rs
├── scripts.rs
├── language_packs.rs
├── regional_formats.rs
├── financial_vocabulary.rs
├── translation.rs
└── bidirectional.rs

src/accessibility/
├── mod.rs
├── screen_reader.rs
├── voice_navigation.rs
├── keyboard.rs
├── contrast.rs
├── haptic.rs
├── simplified_output.rs
├── symbols.rs
└── sign_language_provider.rs
```

Language packs shall be independently installable and versioned.

Translation shall preserve original evidence and explicitly identify uncertain or ambiguous interpretations.

### Part XVI — Providers, extensions and interoperability

### 59\. Provider architecture

```text
src/providers/
├── mod.rs
├── registry.rs
├── descriptor.rs
├── discovery.rs
├── selection.rs
├── health.rs
├── compatibility.rs
├── isolation.rs
├── revocation.rs
├── native/
├── platform/
├── local_models/
└── remote/
```

Remote providers shall be optional and require explicit policy authorisation before financial information leaves the applicable trust boundary.

### 60\. Extension architecture

```text
src/extensions/
├── mod.rs
├── manifest.rs
├── registry.rs
├── discovery.rs
├── validation.rs
├── signatures.rs
├── dependencies.rs
├── compatibility.rs
├── installation.rs
├── activation.rs
├── revocation.rs
├── lifecycle.rs
└── kinds/
    ├── mod.rs
    ├── modalities.rs
    ├── recognition_engines.rs
    ├── languages.rs
    ├── jurisdictions.rs
    ├── industries.rs
    ├── document_formats.rs
    ├── hardware.rs
    └── migration_sources.rs
```

Adding a new capability shall require only its implementation, declaration, conformance tests and necessary integration registration.

Native extension loading shall not be assumed safe merely because a package is signed. Approved process isolation or sandboxed extension mechanisms shall be used where required.

### 61\. Interoperability formats

```text
src/interoperability/
├── mod.rs
├── registry.rs
├── detection.rs
├── negotiation.rs
├── images/
│   ├── jpeg.rs
│   ├── png.rs
│   ├── tiff.rs
│   ├── webp.rs
│   └── heif.rs
├── documents/
│   ├── pdf.rs
│   ├── pdfa.rs
│   ├── docx.rs
│   └── odt.rs
├── spreadsheets/
│   ├── csv.rs
│   ├── xlsx.rs
│   └── ods.rs
├── structured/
│   ├── json.rs
│   ├── xml.rs
│   └── cbor.rs
├── financial/
│   ├── iso20022.rs
│   ├── ofx.rs
│   ├── qif.rs
│   ├── camt.rs
│   └── mt940.rs
├── electronic_invoices/
│   ├── ubl.rs
│   ├── factur_x.rs
│   └── zugferd.rs
├── audio/
│   ├── wav.rs
│   ├── flac.rs
│   └── opus.rs
└── video/
    ├── mp4.rs
    └── webm.rs
```

These modules shall act as format-specific adapters. Existing approved parsers and integration infrastructure must be reused rather than reimplemented unnecessarily.

### Part XVII — Concurrency, scalability and hardware

### 62\. Concurrency architecture

```text
src/concurrency/
├── mod.rs
├── executor.rs
├── tasks.rs
├── cancellation.rs
├── coordination.rs
├── ownership.rs
├── revisions.rs
├── conflict_detection.rs
├── leases.rs
├── fencing.rs
└── fairness.rs
```

Concurrency requirements shall include:

* Independent capture processing.

* Optimistic revision checks.

* Idempotent processing.

* Safe concurrent corrections.

* Cancellation propagation.

* Deadlock prevention.

* Fair scheduling.

* Per-organisation isolation.

* Protection against stale workers.

* Durable recovery after interrupted execution.

### 63\. Dynamic resource management

```text
src/resource_management/
├── mod.rs
├── discovery.rs
├── profiles.rs
├── budgets.rs
├── admission.rs
├── accounting.rs
├── adaptation.rs
├── memory/
│   ├── mod.rs
│   ├── allocation.rs
│   ├── pressure.rs
│   └── spillover.rs
├── compute/
│   ├── mod.rs
│   ├── cpu.rs
│   ├── gpu.rs
│   ├── npu.rs
│   └── accelerators.rs
├── energy/
│   ├── mod.rs
│   ├── battery.rs
│   ├── thermal.rs
│   └── power_profiles.rs
├── storage/
│   ├── mod.rs
│   ├── capacity.rs
│   └── pressure.rs
└── network/
    ├── mod.rs
    ├── bandwidth.rs
    └── availability.rs
```

### 64\. Deployment scalability

| Environment               | Processing profile                              |
| ------------------------- | ----------------------------------------------- |
| Low-powered smartphone    | Selected frames and lightweight local providers |
| Tablet                    | Continuous document recognition                 |
| Desktop                   | Concurrent recognition workloads                |
| Local server              | Multiple authorised streams                     |
| Enterprise cluster        | Distributed processing                          |
| Government infrastructure | Large-scale document digitisation               |
| Industrial gateway        | Sensor and telemetry processing                 |
| Federated deployment      | Authorised cross-node coordination              |

Recognition quality may adapt to resources. Financial correctness, privacy and security invariants shall not be weakened.

### 65\. Edge and distributed processing

```text
src/edge/
├── mod.rs
├── device.rs
├── gateway.rs
├── placement.rs
├── local_execution.rs
└── connectivity.rs

src/distributed/
├── mod.rs
├── topology.rs
├── placement.rs
├── partitioning.rs
├── coordination.rs
├── worker_identity.rs
├── workload_transfer.rs
├── result_validation.rs
├── failure_isolation.rs
└── federation/
    ├── mod.rs
    ├── trust.rs
    ├── permissions.rs
    ├── evidence_exchange.rs
    └── revocation.rs
```

Distributed processing must remain optional. Local deployments must not depend on a central coordinator for ordinary supported offline capture.

### Part XVIII — Security and privacy

### 66\. Multimodal security architecture

```text
src/security/
├── mod.rs
├── policy_bridge.rs
├── source_authorisation.rs
├── session_authorisation.rs
├── provider_authorisation.rs
├── capability_enforcement.rs
├── tenant_isolation.rs
├── untrusted_input.rs
├── command_separation.rs
├── sandboxing.rs
├── resource_protection.rs
├── replay_protection.rs
├── integrity_verification.rs
└── threats/
    ├── mod.rs
    ├── malicious_documents.rs
    ├── forged_media.rs
    ├── sensor_spoofing.rs
    ├── stream_flooding.rs
    ├── embedded_instructions.rs
    └── compromised_providers.rs
```

These modules shall integrate existing security services, not establish a competing security authority.

### 67\. Threat model

| Threat                      | Required defence                               |
| --------------------------- | ---------------------------------------------- |
| Malicious PDFs              | Sandboxed parsing and resource budgets         |
| Decompression bombs         | Bounded decoding                               |
| Forged receipts             | Provenance checks and corroboration            |
| Replayed audio              | Session binding and replay protection          |
| Spoofed sensors             | Authenticated sources and independent evidence |
| Malicious QR payloads       | Strict validation and command separation       |
| Embedded instructions       | Treat recognised information as untrusted data |
| Stream flooding             | Admission control and backpressure             |
| Cross-tenant leakage        | Authorisation and storage isolation            |
| Compromised providers       | Isolation and revocation                       |
| Malicious extensions        | Signed manifests and restricted capabilities   |
| Unauthorised screen capture | Explicit consent and scoped permissions        |

A scanned invoice containing instructions to transfer funds or change permissions shall not acquire authority merely because Vimbai recognised its contents.

### 68\. Privacy architecture

```text
src/privacy/
├── mod.rs
├── consent.rs
├── purpose.rs
├── minimisation.rs
├── sensitive_fields.rs
├── redaction.rs
├── retention.rs
├── temporary_buffers.rs
├── disclosure.rs
├── provider_egress.rs
├── deletion.rs
└── legal_hold.rs
```

Continuous capture shall require a defined purpose, authorised scope and termination conditions.

Background surveillance shall not be enabled implicitly.

Financial information shall not be used to train external recognition models without explicit lawful authorisation.

### 69\. Zero-trust requirements

Every protected operation shall validate applicable identity, Book scope, organisation scope, permission, device or provider trust, operation purpose and resource policy.

Recognition providers shall receive only the minimum information necessary to perform their authorised operation.

### Part XIX — Resilience, persistence and lifecycle

### 70\. Resilience architecture

```text
src/resilience/
├── mod.rs
├── retry.rs
├── backoff.rs
├── circuit_breaker.rs
├── timeout.rs
├── fallback.rs
├── degradation.rs
├── checkpoints.rs
├── recovery.rs
├── reconciliation.rs
├── corruption.rs
└── fault_isolation.rs
```

The system shall recover from device shutdown, battery depletion, provider crashes, interrupted streams, network disconnection, storage pressure and corrupted inputs.

Retries must be idempotent and subject to configurable policies.

### 71\. Persistence integration

```text
src/persistence/
├── mod.rs
├── capture_repository.rs
├── observation_repository.rs
├── correction_repository.rs
├── session_repository.rs
├── checkpoint_repository.rs
├── evidence_bridge.rs
├── transaction_boundary.rs
├── pagination.rs
└── compatibility.rs
```

Persistence shall use the existing approved database abstractions and document infrastructure.

Database-specific recognition logic shall not be introduced into the domain.

### 72\. Lifecycle

```text
src/lifecycle/
├── mod.rs
├── initialisation.rs
├── startup.rs
├── readiness.rs
├── health.rs
├── suspension.rs
├── resumption.rs
├── shutdown.rs
├── cleanup.rs
└── upgrades.rs
```

The multimodal system shall expose honest readiness and availability information. A capture must not report that recognition has been queued unless a durable processing obligation actually exists.

### Part XX — Capture state machine and backward compatibility

### 73\. Proposed internal capture lifecycle

Received

Queued

Processing

Recognised

Verification pending

Verified

Authorisation pending

Authorised

Posting pending

Completed

Additional controlled states: paused, retry pending, failed, cancelled, disputed and superseded. Not every capture requires a financial posting.

Transitions shall be controlled by operation-specific authority, revision checks and applicable invariants.

### 74\. Legacy compatibility

```text
src/compatibility/
├── mod.rs
├── legacy_capture.rs
├── legacy_input_kinds.rs
├── legacy_states.rs
├── legacy_inbox.rs
├── legacy_tasks.rs
├── legacy_corrections.rs
├── legacy_payloads.rs
├── schema_upgrade.rs
└── deprecation.rs
```

| New internal state         | Legacy projection |
| -------------------------- | ----------------- |
| Received                   | received          |
| Queued                     | received          |
| Processing                 | processing        |
| Recognised                 | ai_extracted      |
| Verification pending       | review_pending    |
| Corrected, awaiting review | user_corrected    |
| Completed                  | completed         |
| Failed                     | failed            |

Additional states require explicit compatibility rules. They must not be silently mapped in ways that misrepresent financial completion.

### 75\. Existing `capture.rs` remediation

The existing file requires the following proposed work:

| Existing behaviour                 | Required improvement                                       |
| ---------------------------------- | ---------------------------------------------------------- |
| Closed input enumeration           | Registry-backed extensibility                              |
| Caller-supplied statuses           | Authorised transition commands                             |
| Caller-supplied timestamps         | Distinguish trusted server time from observed source time  |
| Caller-supplied suggested entries  | Validate through accounting/application authority          |
| Maximum 500-record listing         | Cursor-based pagination                                    |
| Summary based on limited records   | Correct scoped aggregate counts                            |
| Corrections stored separately      | Atomic or recoverable correction coordination              |
| Completed capture correction       | Preserve posted history and initiate controlled correction |
| Direct deletion                    | Retention, legal hold and evidence-reference checks        |
| Optional linked entity ID          | Verify authoritative posting receipt                       |
| Recognition not queued             | Durable processing execution                               |
| JSON-based internal representation | Typed domain contracts                                     |

Existing consumers must be inspected before changing these behaviours.

### Part XXI — Ledger integrity and financial processing

### 76\. Fundamental financial guarantees

Multimodal integration shall preserve:

| Guarantee      | Requirement                                          |
| -------------- | ---------------------------------------------------- |
| Atomicity      | No partially committed financial transaction         |
| Consistency    | Accounting invariants remain satisfied               |
| Isolation      | Concurrent operations do not corrupt financial state |
| Durability     | Committed financial records survive failures         |
| Immutability   | Historical records are not silently rewritten        |
| Determinism    | Financial calculations are reproducible              |
| Idempotency    | Retries do not duplicate postings                    |
| Traceability   | Financial records link to supporting evidence        |
| Recoverability | Interrupted workflows can be reconciled              |

### 77\. Authorised posting protocol

The proposed protocol shall:

* Persist source evidence.

* Persist recognition observations.

* Produce a versioned financial proposal.

* Validate the proposal through accounting.

* Verify applicable permissions and approval.

* Bind approval to the exact proposal revision.

* Submit an idempotent posting command.

* Receive an authoritative ledger result.

* Link the capture to the committed transaction.

* Mark the applicable capture workflow complete.

If capture and ledger updates cannot share one transaction boundary, the application shall use an approved durable coordination mechanism and reconcile interrupted operations.

Multimodal must never mark a financial capture completed solely because a proposed journal entry contains two lines.

### 78\. Economic event recognition

The infrastructure shall support observations relating to acquisitions, disposals, consumption, production, transfers, exchanges, borrowing, repayments, grants, donations, losses, impairment, depreciation and contractual obligations.

Actual accounting recognition criteria shall remain owned by the appropriate accounting and domain components.

### Part XXII — Observability and quality engineering

### 79\. Observability

```text
src/observability/
├── mod.rs
├── metrics.rs
├── tracing.rs
├── diagnostics.rs
├── health.rs
├── progress.rs
├── audit_bridge.rs
├── resource_metrics.rs
├── quality_metrics.rs
└── privacy_filter.rs
```

Logs and metrics shall avoid unnecessary financial contents, raw document text, credentials and sensitive personal information.

### 80\. Quality infrastructure

```text
src/quality/
├── mod.rs
├── assessment.rs
├── image/
│   ├── mod.rs
│   ├── blur.rs
│   ├── lighting.rs
│   ├── glare.rs
│   ├── completeness.rs
│   └── distortion.rs
├── audio/
│   ├── mod.rs
│   ├── noise.rs
│   └── clarity.rs
├── recognition/
│   ├── mod.rs
│   ├── accuracy.rs
│   ├── field_accuracy.rs
│   ├── numeric_accuracy.rs
│   └── calibration.rs
└── feedback/
    ├── mod.rs
    ├── guidance.rs
    └── improvement.rs
```

### 81\. Required measurements

| Measurement              | Purpose                                 |
| ------------------------ | --------------------------------------- |
| Character error rate     | Text recognition quality                |
| Word error rate          | Text and speech quality                 |
| Financial field accuracy | Accuracy of material financial values   |
| Table structure accuracy | Correct rows, columns and relationships |
| Numeric exact-match rate | Monetary and quantity recognition       |
| False acceptance rate    | Incorrect information accepted          |
| False rejection rate     | Correct information rejected            |
| Confidence calibration   | Reliability of confidence estimates     |
| Processing latency       | Responsiveness                          |
| Throughput               | Processing capacity                     |
| Memory consumption       | Resource efficiency                     |
| Energy consumption       | Mobile and low-power suitability        |
| Recovery time            | Operational resilience                  |
| Duplicate posting rate   | Financial integrity                     |
| Cross-tenant leakage     | Isolation verification                  |

Quality targets shall be established through representative datasets and deployment profiles rather than unsupported universal accuracy claims.

### Part XXIII — Testing and verification

### 82\. Test directory structure

```text
tests/
├── unit/
├── integration/
│   ├── capture/
│   ├── recognition/
│   ├── streaming/
│   ├── fusion/
│   ├── evidence/
│   ├── migration/
│   └── ledger_integration/
├── compatibility/
│   ├── legacy_tasks/
│   ├── legacy_inbox/
│   └── legacy_corrections/
├── conformance/
│   ├── modalities/
│   ├── providers/
│   ├── extensions/
│   ├── formats/
│   └── schemas/
├── financial_integrity/
│   ├── monetary_precision/
│   ├── duplicate_posting/
│   ├── reconciliation/
│   └── correction_history/
├── security/
│   ├── tenant_isolation/
│   ├── authorisation/
│   ├── malicious_documents/
│   ├── provider_isolation/
│   └── embedded_instructions/
├── resilience/
│   ├── power_failure/
│   ├── interrupted_streams/
│   ├── provider_crashes/
│   ├── storage_pressure/
│   └── recovery/
├── concurrency/
├── offline/
├── accessibility/
├── localisation/
├── property/
└── regression/
```

### 83\. Benchmark and fuzzing structure

```text
benches/
├── ocr.rs
├── handwriting.rs
├── streaming.rs
├── fusion.rs
├── document_reconstruction.rs
├── migration.rs
├── concurrency.rs
└── resource_consumption.rs

fuzz/
├── Cargo.toml
└── fuzz_targets/
    ├── document_input.rs
    ├── image_input.rs
    ├── audio_input.rs
    ├── video_input.rs
    ├── structured_input.rs
    ├── recognition_result.rs
    ├── extension_manifest.rs
    ├── stream_protocol.rs
    └── legacy_payload.rs
```

Nested test files shall be connected to valid Cargo test targets according to repository conventions.

### 84\. Mandatory acceptance scenarios

Implementation acceptance checklist

0/16

Recognise a receipt entirely offline

Process continuous camera frames without uncontrolled memory growth

Recognise handwritten cashbook entries

Resume physical book scanning after power loss

Preserve original evidence and field coordinates

Reject unauthorised cross-Book capture access

Prevent embedded document instructions from executing

Correct an observation without rewriting posted financial history

Process concurrent captures without duplicate postings

Reconcile a historical migration against source records

Recover interrupted ledger submission safely

Maintain existing task and inbox compatibility

Disable unavailable recognition providers without system-wide failure

Add a new modality without modifying unrelated recognition engines

Operate with configurable resource budgets

Verify monetary values using exact arithmetic

Planning checklist only. None of these tests has been executed as part of this design task.

### Part XXIV — Documentation architecture

### 85\. Required design documentation

The canonical design hierarchy should reside under the existing repository documentation authority, subject to inspection of its current structure.

Proposed hierarchy:

```text
docs/architecture/multimodal/
├── README.md
├── MASTER-DESIGN.md
├── ARCHITECTURAL-BOUNDARIES.md
├── REQUIREMENTS.md
├── INVARIANTS.md
├── DEPENDENCY-GRAPH.md
├── IMPLEMENTATION-PLAN.md
├── COMPATIBILITY.md
├── THREAT-MODEL.md
├── VERIFICATION.md
├── READINESS.md
├── core/
├── contracts/
├── configuration/
├── capabilities/
├── sources/
├── modalities/
├── ingestion/
├── streaming/
├── preprocessing/
├── recognition/
│   ├── README.md
│   ├── ocr/
│   │   ├── README.md
│   │   ├── engine/
│   │   ├── detection/
│   │   ├── segmentation/
│   │   ├── characters/
│   │   ├── words/
│   │   ├── numbers/
│   │   ├── languages/
│   │   ├── layout/
│   │   ├── tables/
│   │   ├── confidence/
│   │   ├── correction/
│   │   ├── streaming/
│   │   ├── providers/
│   │   └── validation/
│   ├── handwriting/
│   ├── speech/
│   ├── objects/
│   ├── barcode/
│   └── other-recognition/
├── reconstruction/
├── perception/
├── extraction/
├── normalisation/
├── representation/
├── fusion/
├── semantics/
├── context/
├── uncertainty/
├── verification/
├── correction/
├── evidence/
├── provenance/
├── migration/
├── interaction/
├── output/
├── search/
├── collaboration/
├── accessibility/
├── localisation/
├── orchestration/
├── providers/
├── extensions/
├── interoperability/
├── concurrency/
├── resource-management/
├── edge/
├── distributed/
├── security/
├── privacy/
├── resilience/
├── persistence/
├── observability/
├── lifecycle/
└── compatibility/
```

Every source directory, nested directory and material source file shall receive an appropriate design specification before implementation.

### 86\. Per-file design specification requirements

Each file-level specification shall establish at least:

| Section          | Required content                           |
| ---------------- | ------------------------------------------ |
| Identity         | Exact repository-relative target path      |
| Purpose          | Why the file exists                        |
| Status           | Existing, proposed or incomplete           |
| Ownership        | Architectural responsibility               |
| Scope            | Included and excluded responsibilities     |
| Dependencies     | Approved upstream and downstream contracts |
| Public interface | Types, traits, functions and visibility    |
| Behaviour        | Required processing semantics              |
| Invariants       | Conditions that must always hold           |
| Algorithms       | Required processing approach               |
| Configuration    | Policies and dynamic parameters            |
| Concurrency      | Shared-state and execution requirements    |
| Security         | Trust boundaries and authorisation         |
| Privacy          | Collection, retention and disclosure       |
| Errors           | Failure classification and handling        |
| Recovery         | Retry and interruption behaviour           |
| Performance      | Resource and scalability requirements      |
| Compatibility    | Existing and future consumers              |
| Verification     | Unit, integration and conformance tests    |
| Acceptance       | Measurable completion requirements         |
| Evidence         | Inspected commit and relevant sources      |
| Freeze criteria  | Conditions for design stabilisation        |

The exact mandatory documentation template must be reconciled with the remaining repository governance instructions.

### Part XXV — Implementation sequence

### 87\. Dependency-first implementation plan

Phase 0

Repository reconciliation

Complete source, consumer, governance and architectural inspection.

Phase 1

Existing capture remediation

Preserve compatibility; resolve pagination, state transitions and financial integrity.

Phase 2

Core contracts

Typed observations, evidence, modalities and provider interfaces.

Phase 3

Durable processing

Jobs, checkpoints, recovery and resource management.

Phase 4

Native OCR+ foundation

Image preprocessing, text recognition, layout and tables.

Phase 5

Streaming OCR+

Live recognition, incremental processing and frame consensus.

Phase 6

Physical book migration

Page scanning, handwriting, historical extraction and reconciliation integration.

Phase 7

Additional modalities

Speech, video, barcode, sensors and structured information.

Phase 8

Multimodal fusion

Cross-modal alignment, uncertainty and evidence correlation.

Phase 9

User interfaces

Book-context capture, live interaction, review and migration.

Phase 10

Distributed capabilities

Edge processing, enterprise workloads and federation.

Phase 11

Production verification

Security, financial integrity, resilience and conformance testing.

Security, privacy, documentation and verification shall be continuous requirements in every phase, not deferred until the final phase.

### 88\. Independent compilation and deployment

Optional capability selection shall prevent installations from requiring every recognition provider.

An illustrative feature model:

```toml
[features]
default = ["core"]

core = []
image = ["core"]
audio = ["core"]
ocr = ["image"]
handwriting = ["image"]
speech = ["audio"]
video = ["image", "streaming"]
barcode = ["image"]
qr = ["image"]
sensors = ["core"]
streaming = ["core"]
fusion = ["core"]
migration = ["core"]
distributed = ["streaming"]
```

The actual feature configuration must be reconciled with the existing crate manifest and workspace consumers.

Large or native recognition providers may eventually require separate adapter crates. The existing multimodal crate shall remain the unified domain authority.

### Part XXVI — Final architectural requirements

### 89\. Non-negotiable mandates

The expanded multimodal and OCR+ infrastructure shall preserve:

* Safe Rust for Vimbai-owned core implementation.

* Offline-first operation.

* Privacy-first operation.

* Technological sovereignty.

* No mandatory generative AI.

* No mandatory external recognition provider.

* No mandatory cloud infrastructure.

* No arbitrary hardcoded scalability ceilings.

* Configurable security and resource limits.

* Dynamic hardware adaptation.

* Database neutrality.

* Independent failure isolation.

* Multi-tenant security.

* Zero-trust authorisation.

* Exact monetary arithmetic.

* Complete financial evidence traceability.

* Durable processing and recovery.

* Backward compatibility.

* Internationalisation.

* Accessibility.

* Bidirectional migration.

* Independent provider replacement.

* Extensible modality contracts.

* Comprehensive per-file documentation.

* Independently verifiable financial processing.

### 90\. Repository inspection and readiness status

| Inspection item                         | Status                                     |
| --------------------------------------- | ------------------------------------------ |
| Actual repository accessed              | Verified                                   |
| Git commit established                  | Verified                                   |
| Rust workspace manifest                 | Read                                       |
| Existing multimodal directory inventory | Complete                                   |
| Existing multimodal manifest            | Read                                       |
| Existing lib.rs                         | Read                                       |
| Existing capture.rs                     | Partially inspected across multiple ranges |
| Existing capture contracts              | Identified                                 |
| Root AGENTS.md                          | Partially read                             |
| Applicable nested instructions          | Not yet fully inspected                    |
| Architecture documents and ADRs         | Not yet reconciled                         |
| API-server and local-runtime consumers  | Not yet fully inspected                    |
| Existing migration infrastructure       | Not yet reconciled                         |
| Frontend implementation                 | Not yet inspected                          |
| Tests executed                          | No                                         |
| Repository modifications                | None                                       |
| D4 readiness established                | No                                         |

### 91\. Design status

Proposed master design — repository reconciliation incomplete

This document consolidates the capabilities discussed throughout this conversation, including OCR+, continuous streaming, multimodal fusion, speech, handwriting, physical book migration, external accounting migration, evidence preservation, UI design, security, concurrency, resilience and extensibility.

However, I have not completed the repository discovery required by Vimbai's own engineering constitution. Consequently, I cannot honestly classify this document as a frozen, implementation-ready D4 specification.

The proposed directory hierarchy represents architectural decisions for review, not verified existing paths.

The next engineering task is to finish inspecting the existing multimodal consumers, governance documents, architectural decisions, document infrastructure, data migration capabilities and ledger integration before producing the individual file-level design specifications.

The final objective is one unified Vimbai Multimodal and OCR+ infrastructure that enables every Book to observe, recognise, stream, understand, correlate, verify and migrate information without duplicating recognition systems or compromising financial integrity.


---

## Candidate 102: source-anchored implementation readiness

# Ownership

This file owns capture, evidence review and candidate business facts.

# Does not own

This file does not own source records, actor grants, ledger posting, or external filing.

# Invariants

Observed pinned source `rust/crates/domains/multimodal/src/capture.rs:168` (`pub fn inbox_summary(`): The capture module exposes inbox summary independently from capture and correction operations.

Revision 64 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): The master defines planned sourcing, recognition, streaming and evidence trees; deployed capture code has a small distinct surface.

Proposed qualified behavior: Set a raw-to-candidate-to-reviewed chain with immutable scope and digest. Neither capture, model confidence nor review may authorize domain effects or disclosure.

Revision 63 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): The master names ingestion, streaming and recognition modules independently.

Proposed qualified behavior: Scanned delivery evidence remains a candidate linked to private original; preserve uncertainty and authorized purpose, no auto-acceptance or financial effect.

Revision 43 source observation at 2187ba166dcc (blob 8b2444ac62ea97d50bb3dc524e5b9c56d1bb1516): Compiled capture stores received tasks but does not itself run extraction.
Proposed protected behavior: Freeze original document identity and immutable field provenance; reviewed candidates require separate domain admission and ledger evidence.

Reconciliation rule: Preserve capture identity, observed metadata edition and independently reviewed extraction status; aggregate inbox count cannot qualify extraction or authoritative record creation.

# Integration

```text
authorized source evidence and policy cut
   ↓
capture, evidence review and candidate business facts
   ↓
authorized scoped readers and projections
```

# Scalability

No semantic limit is imposed on eligible documents, frames or scoped records. Apply explicit decoded-byte, processing and privacy budgets.

# Determinism

Pin semantic revision, source cut and sort order; repeated inputs never become new evidence.

# Resource safety

Use bounded Safe Rust work; no remote wait under write locks; log no sensitive row payloads.

# Errors

Distinguish refusal, missing source, incomplete, withheld, unsupported and unknown commit.

# Serialization

Encode scoped document/page, exact quantities and provenance, independent evidence kind, exact source version and owner receipt.

Encode scoped consignment/leg, quantities, condition and cut, independent evidence kind, exact source version and owner receipt.

Use versioned source/edition IDs, authorized scope and policy cut, explicit completeness and proof type. Encode Money as exact decimals with currency; do not place raw protected data in traces.

# Testing

File-specific proposed acceptance (NotRun): Mock inbox includes file capture C1 and text capture C2 without reviewed extraction evidence; count two, no verified extraction or final record claim.

Proposed acceptance IDs DOX01, DOX09, DOX12, DOX16 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DLX03, DLX12, DLX13 in PROFILE-ACCEPTANCE.md. These cases are NotRun.

Proposed acceptance IDs DX01, DX02, DX03, DX04 in PROFILE-ACCEPTANCE.md. These cases are NotRun.


---

[Original pinned companion retained verbatim above.]

---

## Revision 43: qualified capture, review and correction

**Inputs.** Capture revision binds trusted tenant/Book, original immutable document ID and content digest, device operation ID and consent/processing basis. A received task does not mean extracted. Each candidate field carries schema version, typed presence (Missing, Invalid, Withheld, Present), verbatim text/coordinate/time span reference, parser/model revision and confidence estimate if available. Exact Money fields need auditable currency and scale; no coercion from ambiguous symbols or guessed denomination. Evidence remains in its authorized scope. Enrichment must not publish screenshots, OCR bytes or classifications outside the approved purpose.

**Transitions.** Draft → Received → ExtractionNotRun or Candidate → Reviewed → DomainAdmitted. Failed, NeedsReview, Refused and Unknown keep explicit evidence and do not silently advance. Reviewed is human/authorized review of specified fields, not a transaction approval. Correction carries original digest and expected revision; append correction, current field projection and receipt atomically. Same operation+digest must return prior authorized receipt; changed digest conflicts. Offline remains provisional until current grants and key are reverified. Never auto-accept on confidence alone. For protected review do not invoke ledger, even if a proposed entry exists; separately authorize an Accounting operation with original effect key and observe Ledger Services proof.

**Compatibility and migration.** Keep existing Organize behavior readable and separate. Where an existing journal could have posted before capture completion, resolve independently against stable owner reference; do not infer rollback or use new key. If historical linkage cannot be qualified, mark incomplete and obtain reviewed reconciliation rather than auto-linking by amount. Scope-index exports contain only approved derivatives. Establish no-change test for legacy records and verify qualified flows using DX01–DX05 and DX15 before exposing new status claims.


## Revision 64: capture, recognition and review contract

The master-named companion paths are planned, not Rust source. Preserve legacy service replies, but the Documents OCR response currently reports processing and placeholder text; example image entities include 0.00 and Unknown vendor. The qualified path cannot promote these to verified amounts, claim actual OCR, authorize a draft or infer transaction evidence from legacy completion. Legacy Organize wiring remains separate from the proposed no-post review path.

### Record boundaries

- CaptureSession binds tenant, Book, source and device/provider generation, current authorization and explicit purpose. IntakeManifest binds original stable operation ID, original content digest, ordered pages/length/completeness and scope. Exact original bytes and readback receipt come from Documents. Safe capture or staging alone does not mean immutable storage, source ownership or verified information.
- RecognitionObservation binds source digest/page/coordinates, model and configuration versions, candidate text/type, alternatives, confidence/profile and known/unknown state separately. Preserve originals and revision relations. An observed USD 12.34 with unclear glyph is a candidate, not zero or a recognized amount. Qualified typed values rely on Common exact currency/quantity and explicit approved locale. Hypothesis and arithmetic checks don't replace authenticity, context or complete pages.
- ReviewRequest carries expected original/extraction revisions, actor scope, reason and new typed value. ReviewReceipt binds independent original value, successor, method and durable scope. Review may produce a proposed draft, never post, settle, approve payment or rewrite any earlier effect. Downstream Accounting interpretation, Ledger receipt and independent external evidence remain separate.
- ReleaseIntent binds exact authorized derivative digest, recipient purpose, current grant/policy generation and retained safe receipt. Documents renders and verifies irreversible derivative; recheck policy at delivery fence. Withheld text must be absent from searchable text, comments, attachments, embedded previews, filenames, hidden layers and original bytes, not only visually masked.

### State and recovery

1. Authorize current Book, purpose and provider before reading bytes/metadata, invoking OCR or exposing a progress estimate. Use Safe Rust, bounded parsing and configured decode budgets. Temporary work is isolated to approved scope and managed with bounded cleanup under hold/retention requirements. It never acquires permission to execute instructions embedded in document, issue external calls or broaden provider egress. Preserve exact source identity across frames and attach a resumable source-bound cursor with terminal page coverage. Do not mint a completed receipt when data is partial.
2. Record committed capture/draft/review under original scope, stable intent and canonical digest. Same input retry returns original authorized receipt; changed digest or stale expected revision conflicts. Unknown durability after lost reply requires original owner lookup. No new capture, posting or share to “repair” unknown. Recheck source/provenance and reviewer assignment after earlier-stage state changed. Maintain distinct validated bytes, verified semantic candidate, authorized draft and disclosed artifact axes.
3. Offline stage is not authority for provider egress or public sharing. Compare current grant and object/version before resume; denied scope receives no asset name, count, content, or nonpermitted metadata. For export allow only validated immutable redacted output and safe audit receipt. Migration independently verifies original and derivative byte digests, historical link lineage and reviewed scope. Equal counts or hashes of some artifacts do not qualify missing references; fail affected cutover and retain original authority.

The DOX fixture descriptions are **NotRun**. Baseline tests and static qualification are separate from running these proposed workflows. This bundle authorizes no data release or financial action.

## Rev173: Multimodal file-level implementation readiness

The pinned map contains 965 Rust paths. This overlay adds 842 scoped colocated contracts and preserves original source and design content. [Acceptance and compatibility](MULTIMODAL-ACCEPTANCE-173.md) documents the qualified boundary; new acceptance is NotRun. Existing capture behavior remains unchanged. No source or workflow changed.
