# Claim-to-evidence register

*QuantumShield Labs · Companion to public edition 1.0.0 · 30 November 2026*

This register accompanies [the technical whitepaper](whitepaper.md). Each entry identifies the kind of evidence, the artifact a reviewer can inspect and the boundary of the conclusion. Most sources are pinned to the edition’s public protocol revision. The CLI trial links to its own historical revision.

## Protocol and authentication

| Claim | Primary evidence | Scope of the conclusion |
| --- | --- | --- |
| An ordinary Suite-2 body key depends on both directional chain contributions. | **Specified and executed.** [DOC-CAN-003 §3.3][c3], [Rust derivation][arith], [three-step vector][mk], [recorded CI][suiteci]. | The vector starts with supplied chain keys. The Rust and Python actors ran the hybrid-key cases. |
| Peer authentication and suite selection precede session initialization. | **Specified and implemented for named callers.** [Establishment interface][est], [qsc handshake][hand], [invitation caller][inv]. | The current invitation caller and the explicit-suite lane have different negotiation paths. Verify how the original identity pin was obtained. |
| Covered changes to the suite or associated data are rejected. | **Specified and exercised.** [Downgrade vectors][down], [associated-data vectors][advec], [Suite-2 CI steps][suiteci]. | The tests cover the inputs and entry points they invoke. |
| Fresh PQ contributions are sparse while both message-key chains advance on ordinary messages. | **Specified and implemented.** [DOC-CAN-004][c4], [ratchet implementation][rat], [reseed vectors][reseed]. | Ordinary chain advancement adds no fresh entropy. Reseed acceptance requires an authenticated transition and an eligible target. |
| An out-of-order key can be saved and consumed once. | **Exercised for named traces.** [Out-of-order and replay vectors][ooo], [state-preservation record][oooev]. | Receiver limits and expiry bound retained keys. A failed authentication should preserve the saved key for an authentic arrival. |
| Fresh contributions restore secrecy in particular modeled compromise schedules. | **Symbolically analyzed.** [Queries Q3–Q5 and negative controls][sym], [formal CI jobs][formalci]. | The model assumes authenticated setup and ideal primitives. The report records an extension that did not terminate. |
| The key-transparency verifier checks signed heads and proofs under the selected profile. | **Specified and exercised.** [Key-transparency profile][c8], [consistency and refusal record][ktev]. | Verifier checks leave deployment-wide consistency and the behavior of ordinary Desktop contacts to be established separately. |

## Identity and durability

| Claim | Primary evidence | Scope of the conclusion |
| --- | --- | --- |
| Local state protection and rollback detection depend on the selected vault profile. | **Implementation and successor contract.** [Public qsc vault][pvault], [C07 rollback and durability][k7]. | Local encrypted state and a hardware-backed freshness authority have different trust and availability requirements. |
| Interrupted first-save recovery has focused Linux development evidence. | **Maintainer-reported.** [Dated November 27 account][status], [public repository summary][proto]. | The public account describes recovery of a completed first save or recognition of an unfinished one. Installed clean-device identity recovery and peer continuity remain open. |
| The Desktop prototype and the CLI exercise different callers. | **Inspectable dependency and interface.** [Desktop README][d], [Tauri manifest][dpin]. | Local setup and invitations are available. A passing CLI test or simulated conversation does not establish ordinary Desktop messaging. |

## Transport and delivery

| Claim | Primary evidence | Scope of the conclusion |
| --- | --- | --- |
| Two qsc clients interoperated with real relay and external-object service code in a local trial. | **Executed.** [NA-0640 report, §4][stack], [original harness][stacktest]. | Byte-matched message and attachment, returned client confirmation, and one authentication refusal. In-process services and seeded fixtures. |
| The relay supports leased retrieval and acknowledgement. | **Implemented and exercised.** [Server store][sstore], [configuration][sconf], [client lease-only transition][leasetest]. | Transport acknowledgement concerns a mailbox operation. Persistent retention and behavior under faults depend on configuration and workload. |
| The published CLI attachment trial used a separate encrypted-object service. | **Specified and exercised.** [Attachment cipher][c7], [service contract][adur], [trial][stack]. | The trial supplies no evidence that successor inline-file delivery works in Desktop. |
| The successor binds device confirmation to durable message processing. | **Specified.** [Ownership and accounting][k4], [dispatcher dispositions][k5]. | A matching authenticated receipt has meaning to the sender. Courier acceptance and storage acceptance are earlier events. |
| A verified receipt constrains when the recipient device was active. | **Inference.** [Public delivery-receipt analysis][webreceipt]. | A person might read the message much later. A missing receipt could reflect several different outcomes. |
| A relay or network observer can see traffic metadata. | **Threat model and service behavior.** [Metadata inventory][meta], [relay scope][s], [deployment analysis][deploy]. | Visibility depends on the observer’s vantage point, termination, logging and retention. |
| Mixing and asynchronous storage could reduce sender–recipient linkability. | **Proposed QSL composition using upstream mechanisms.** [Katzenpost threat model][mix], [Pigeonhole protocol][ph], [QSL project status][status]. | QSL still needs a two-client integration and a separate measurement of what observers can infer. |

## Reproducibility and qualification

| Claim | Primary evidence | Scope of the conclusion |
| --- | --- | --- |
| Public automation recorded checks on the selected protocol revision. | **Recorded executions.** [Suite-2][suiteci], [formal jobs][formalci], [Linux qsc][linci], [macOS qsc][macci]. | Inspect the individual job and step, configuration and commit. A workflow title alone does not specify which cases ran. |
| Independent human review and release qualification are outstanding. | **Published review and readiness records.** [External review package][package], [release-readiness map][ready], [public claim boundary][bound]. | A reviewer package documents what can be assessed. The project makes no claim of a completed external security audit. |

[c3]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/canonical/DOC-CAN-003_QSP_Suite-2_True_Triple_Ratchet_v5.0.0_DRAFT.md
[arith]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/tools/refimpl/quantumshield_refimpl/src/suite2/ratchet.rs#L295-L315
[mk]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/inputs/suite2/vectors/qshield_suite2_mk_hybrid_vectors_v1.json
[suiteci]: https://github.com/QuantumShieldLabs/qsl-protocol/actions/runs/46123867560
[est]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/tools/refimpl/quantumshield_refimpl/src/suite2/establish.rs
[hand]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/qsl/qsl-client/qsc/src/handshake/mod.rs
[inv]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/qsl/qsl-client/qsc/src/invite/mod.rs
[down]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/inputs/suite2/vectors/qshield_suite2_downgrade_vectors_v1.json
[advec]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/inputs/suite2/vectors/qshield_suite2_transcript_vectors_v1.json
[c4]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/canonical/DOC-CAN-004_QSP_SCKA_Sparse_Continuous_Key_Agreement_v1.0.0_DRAFT.md
[rat]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/tools/refimpl/quantumshield_refimpl/src/suite2/ratchet.rs
[reseed]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/inputs/suite2/vectors/qshield_suite2_pq_reseed_vectors_v1.json
[ooo]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/inputs/suite2/vectors/qshield_suite2_ooo_replay_vectors_v1.json
[oooev]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/governance/evidence/NA-0243_skipped_key_decrypt_no_mutation_audit.md
[sym]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/design/DOC-G4-002_Suite2_DH_PQ_Composition_Symbolic_Analysis_ProVerif_v0.1.0_DRAFT.md
[formalci]: https://github.com/QuantumShieldLabs/qsl-protocol/actions/runs/46123867594
[c8]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/canonical/DOC-CAN-008_QSP_Key_Transparency_Profile_and_Bundle_Signature_Closure_v0.1.0_DRAFT.md
[ktev]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/governance/evidence/NA-0242_kt_consistency_no_mutation_audit.md
[pvault]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/qsl/qsl-client/qsc/src/vault/mod.rs
[k7]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/ops/contracts/C07_rollback_and_durability.md
[status]: https://quantumshieldlabs.org/progress/
[proto]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/README.md
[d]: https://github.com/QuantumShieldLabs/qsl-desktop/blob/b4abe3e2638f4e1e2e23d73a133e037894c889aa/README.md
[dpin]: https://github.com/QuantumShieldLabs/qsl-desktop/blob/b4abe3e2638f4e1e2e23d73a133e037894c889aa/src-tauri/Cargo.toml
[stack]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/6b5e5a854dffd77d557608a529b588ed25a95441/docs/governance/evidence/NA-0640_as_built.md
[stacktest]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/6b5e5a854dffd77d557608a529b588ed25a95441/qsl/qsl-client/qsc/tests/NA_0640_full_stack_e2e.rs
[sstore]: https://github.com/QuantumShieldLabs/qsl-server/blob/8e87a4b7c7609f0514260e2820505e1e73e4098b/src/store.rs
[sconf]: https://github.com/QuantumShieldLabs/qsl-server/blob/8e87a4b7c7609f0514260e2820505e1e73e4098b/docs/CONFIGURATION.md
[leasetest]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/governance/evidence/NA-0770_as_built.md
[c7]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/canonical/DOC-CAN-007_QATT_Attachment_Encryption_Context_and_Part_Cipher_v0.1.0_DRAFT.md
[adur]: https://github.com/QuantumShieldLabs/qsl-attachments/blob/fb284adf08618cc5755bd9cdd2f642bd7fa41e22/docs/NA-0009_durability_recovery_contract.md
[k4]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/ops/contracts/C04_ownership_and_accounting.md
[k5]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/ops/contracts/C05_dispatcher_and_gui.md
[webreceipt]: https://quantumshieldlabs.org/technology/delivery-receipts/
[meta]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/privacy/DOC-G5-001_Metadata_Threat_Model_v1.0.0_DRAFT.md
[s]: https://github.com/QuantumShieldLabs/qsl-server/blob/8e87a4b7c7609f0514260e2820505e1e73e4098b/README.md
[deploy]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/audit/THREAT_MODEL_DEPLOYMENT_AND_CONTACT_GRAPH.md
[mix]: https://katzenpost.network/docs/threat_model/
[ph]: https://katzenpost.network/docs/specs/pigeonhole/
[linci]: https://github.com/QuantumShieldLabs/qsl-protocol/actions/runs/46123867628
[macci]: https://github.com/QuantumShieldLabs/qsl-protocol/actions/runs/46123867688
[package]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/public/EXTERNAL_REVIEW_PACKAGE.md
[ready]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/public/RELEASE_READINESS_EVIDENCE_MAP.md
[bound]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/public/SUITE2_TRIPLE_RATCHET_CLAIM_BOUNDARY.md
