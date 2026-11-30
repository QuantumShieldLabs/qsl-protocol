# Content protection, delivery and recovery in a private messenger

*QuantumShield Labs · Technical whitepaper · Public edition 1.0.0 · 30 November 2026*

A sender can derive the right encryption key, get a successful reply from a storage service and still have no evidence that the recipient’s device processed anything. QuantumShield Labs (QSL) studies those three events separately. This paper follows a message from its two chain keys through storage and device confirmation. It asks what a network observer, a service operator and the sender can learn at each point.

The strongest published system result is a command-line trial. Two isolated qsc clients used real relay and attachment-service code, exchanged a message and confirmation, and verified the received message and file against the originals. The harness supplied local services and seeded session fixtures. The public Desktop prototype supports setup, invitations and contacts. Desktop messaging and a two-client exchange over Katzenpost/Pigeonhole remain development goals. [Original trial, §4][stack] · [Harness][stacktest] · [Desktop scope][d] · [Claim register](claim-to-evidence.md)

## Scope and revisions

The protocol section describes the QSP v5.0.0 Suite-2 draft, identified by the tuple `(0x0500, 0x0002)`. The version matters because an earlier protocol assigned the same suite number in a different namespace. DOC-CAN-003 defines the ratchet and wire format. DOC-CAN-004 defines sparse continuous key agreement. The successor application contracts add persistence, scheduling and delivery obligations. A vector for the ratchet cannot establish whether an application satisfies those contracts. [Suite-2 draft][c3] · [Sparse key agreement][c4] · [Successor plan][plan]

| Public revision | What the reader can inspect |
| --- | --- |
| [Protocol and qsc · 4092efdd][proto] | Canonical drafts, Rust reference code, conformance inputs, qsc client and dated test records. |
| [Desktop · b4abe3e2][d] | Tauri application and its [separate qsc dependency pin][dpin]. The application does not automatically consume the latest protocol revision. |
| [Relay · 8e87a4b7][s] | Mailbox admission, leased retrieval, expiry and invitation services. |
| [Attachments · fb284adf][a] | A separate object service used by the published CLI file-transfer trial. |

These are the public revisions examined for this edition. Historical results below link to the revisions used in the original work. The [release-readiness map][ready] and [reviewer package][package] identify outstanding review and qualification work.

## Who can observe a message?

| Observer | Information available at that vantage point |
| --- | --- |
| Network observer | Addressing at the observed link, timing, traffic volume, packet sizes or size classes and periods of activity. An observer with visibility at multiple links can compare those events. |
| Relay or object-service operator | Mailbox or object accesses, ciphertext lengths, ordering and the times of writes and reads. The operator can delay, drop or retain ciphertext without possessing its content key. |
| Verified contact | The content it receives, its own copy of the conversation and any authenticated device receipts it can verify. |
| Holder of a disk image | Encrypted local state, and potentially an older valid snapshot. Freshness depends on what independent checkpoint or hardware authority remains trustworthy. |

Encrypting a payload changes what an observer can read. Batching, mixing and asynchronous retrieval change the observations available for timing analysis. An authenticated receipt creates a separate observation for the sender, who is entitled to read it. Any privacy measurement needs to identify which of these parties it represents. [Metadata threat model][meta] · [Deployment and contact graph][deploy] · [QSL receipt analysis][webreceipt]

## How Suite-2 derives a message key

The draft starts with authenticated session material, classical Diffie–Hellman input and a post-quantum shared secret. It binds the session ID, protocol version and suite. Each direction has separate chain state. A reviewer checking who authenticated the peer has to follow the qsc handshake and its caller as well as the reference initialization routine. The trust decision that associates a verified key with a person sits outside the ordinary message-key vector. [Establishment requirements][c3] · [Handshake source][hand] · [Initialization routine][est]

For an ordinary message, each endpoint derives a per-message contribution and a successor state from **each old chain key**. The hybrid combiner takes the classical contribution as its KMAC key. Its input is the post-quantum contribution followed by a single byte. The resulting 32 bytes key AES-256-GCM for the message body. The two next-chain values become the inputs for the next message. [DOC-CAN-003 §3.3][c3] · [Rust derivation, lines 295–315][arith]

```text
K(key, label, input) = KMAC256(key, input, 32 bytes, "QSP5.0/" || label)

ec_mk   = K(CKec, "MK",   0x02)    next_ec = K(CKec, "CK",   0x01)
pq_mk   = K(CKpq, "PQMK", 0x02)    next_pq = K(CKpq, "PQCK", 0x01)
body_mk = K(ec_mk, "HYBRID", pq_mk || 0x01)
```

Here `0x01` and `0x02` each denote one byte, the customization string is ASCII, and `||` denotes concatenation. KMAC’s output length above is expressed in bytes. The draft also specifies header encryption, associated data, nonces and rejection behavior. Matching the body key alone leaves all four to be checked. [KMAC standard][stdkmac] · [Wire and associated data][c3] · [Transcript vectors][advec]

### A worked three-message vector

In the public synthetic case **S2-MK-ACCEPT-0001**, the starting classical chain key contains bytes `00` through `1f`, and the post-quantum chain key contains `20` through `3f`. After each step use both successor keys. The first three expected body keys, in order, are shown below. [Machine-readable vector][mk]

```text
0  9803eca7c9240bf30cbb15daba024bd764faa83f3dcd3e3c4cf480b9d637ddd2
1  f66309db249f0821bc67f066aa1298146e752d5e3c1d113f31f522a63b2fc04d
2  e7a26bc1e55e33860ed0d0ad9aaaf7f82ee2e587c9d53ffd822e41b6172fc5de
```

An OpenSSL KMAC-256 calculation for this edition reproduced all three body keys and the two final chain keys in the vector. The recorded Suite-2 CI job also ran the hybrid vectors against the Rust reference actor and a Python actor. These checks begin with supplied chain keys. A handshake test must establish how two parties came to hold matching authenticated state. [Expected final chains][mk] · [Recorded CI steps][suiteci] · [Establishment vectors][initvec]

### Sparse refresh, reordering and compromise

Both chains advance on ordinary traffic. Fresh post-quantum entropy enters at selected boundaries through ML-KEM-768. A recipient advertises a key and target ID. Its peer encapsulates to that target. The protocol binds the target and ciphertext, and the receive transition consumes the target once. Ordinary chain advancement from exposed state cannot supply fresh entropy by itself. [DOC-CAN-004][c4] · [Reseed vectors][reseed]

The distinction affects the secrecy argument. On a PQ-only boundary the carrier body uses the pre-reseed chains. Subsequent messages can benefit from the fresh secret. On a combined boundary the implementation applies the DH transition first and uses the intermediate root for the PQ update. Compromise must end, the relevant fresh contribution must remain secret, and the peers must authenticate and commit the update. Each is an assumption about the exchange. [Rust ratchet][rat] · [Composition study][sym]

A receiver also needs bounded state for ordinary messages that arrive out of order. It can retain a skipped message key, consume it on successful authentication, and preserve it after a failed authentication so the genuine message can still arrive. Eviction and expiry bound what the receiver can recover. The public out-of-order and replay vectors let a reviewer inspect particular transitions and refusal outcomes. [Out-of-order vectors][ooo] · [Recorded state-preservation checks][oooev]

## Identity, durability and recovery

A cryptographic state transition has an external consequence. If a device releases ciphertext and restarts from an older sending chain, it may attempt to create a second result for the same logical operation. The successor vault contract orders the effects. Prepare and sync the encrypted successor, advance the authorized checkpoint, promote the selected image, and release the output authorized by that commit. When a reply is lost, recovery must first determine which authenticated state won. [C07 rollback and durability contract][k7] · [C04 ownership and accounting][k4]

An encrypted vault can pass an integrity check and still be old. In the local-checkpoint profile, rolling back both the vault and its checkpoint can produce a self-consistent earlier view. A hardware-backed profile changes the freshness assumption and brings its own enrollment, hardware and recovery requirements. The public qsc implementation also has a passphrase-based vault path with Argon2id and ChaCha20-Poly1305. These choices address different threats. [Vault implementation][pvault] · [C07 trust profiles][k7]

The November 27 maintainer report describes focused Linux development checks of an interrupted first identity save. A separate process recovered a completed save or recognized an unfinished operation in the reported cases. The next system-level question is whether an installed client can recover the same identity on a clean device, re-establish peer continuity and resume the right pending operations. That requires evidence from the actual application and storage profile. [Dated maintainer report][status] · [Public protocol status][proto] · [Public device contract][k1]

## From local commit to device confirmation

In the published CLI stack, the sender submits an encrypted frame to a relay mailbox. The recipient retrieves under a lease. A relay acknowledgement governs the mailbox operation. An authenticated confirmation from the recipient has a different origin. A service can accept storage while the recipient is offline. Silence after submission is compatible with delayed retrieval, lost traffic or a delayed reply. [Relay storage implementation][sstore] · [Lease behavior][leasetest] · [Receipt research note][webreceipt]

| Event | What the sender can conclude |
| --- | --- |
| Local commit | A recoverable local record authorizes the operation, assuming the selected durability profile holds. |
| Service accepts a write | The service reports acceptance. Recipient processing is still unknown. A courier accepting a request in the proposed KP path is an earlier event still. |
| Sender verifies a matching device receipt | The recipient device processed the corresponding message before the receipt arrived. The sender learns a bound on device activity. Whether a person read the message remains unknown. |

The successor design requires durable recipient admission before it releases a device receipt. Retaining the exact committed operation allows a retry to refer to the same logical message after a lost reply. The historical CLI confirmation and the successor receipt have different formats. Evidence about one applies to the other only after the actual application caller is exercised. [Dispatcher and GUI contract][k5] · [Ownership contract][k4] · [Original CLI experiment][stack]

### What the full-stack trial demonstrated

NA-0640 exercised two isolated qsc clients and real mailbox and attachment handlers on the same host. The test harness used seeded session fixtures and mock vaults. In open relay mode the receiving client compared the message bytes with the original, and the sending client observed device confirmation. An attachment of **6 MiB + 321 bytes** traversed the separate encrypted-object service and was verified byte for byte after retrieval. A second case exercised bearer-authenticated messaging and refusal of a wrong bearer. [Original report, §§2–4][stack] · [Harness and assertions][stacktest]

This result shows that the named client and service revisions interoperated in the tested configuration. It leaves independent device setup, crash recovery across an exchange, ordinary Desktop messaging and delivery through KP open. The reported wall time covers the entire test workload. It cannot be used as a message-latency or file-throughput figure. [Original trial limits][stack] · [Desktop capabilities][d] · [Attachment service scope][a]

## Planned Katzenpost and Pigeonhole transport

To reduce the intelligence an observer can gather, QSL proposes carrying sealed records through the **Katzenpost mixnet** to **Pigeonhole**. The sender writes through its route. The recipient later accesses storage through its own route using a read capability. Upstream Katzenpost uses layered Sphinx packets, mixing delays and cover traffic. Pigeonhole separates the courier’s role from that of storage replicas. The proposed composition lets the endpoints be online at different times. [Katzenpost threat model][mix] · [Pigeonhole specification][ph] · [Echomix research paper][mixpaper]

Under the proposed QSL design, the application owns its durable operation, ciphertext and device-confirmation state. A courier accepting a request, storage accepting a write and a recipient issuing a receipt are three separately attributable events. On the reverse path the recipient becomes the writer. A contact who verifies the receipt learns something about that device’s activity even if a passive observer cannot link the two accesses. [Public delivery analysis][webreceipt] · [Dispatcher contract][k5]

A useful first integration experiment would use two independent application instances, test retrieval by a previously offline recipient, and interrupt the path between storage acceptance and sender confirmation. Record enqueue-to-storage and enqueue-to-confirmation distributions separately, alongside retries, bytes in each direction and queue residence. A separate traffic study would compare the observations available during idle time, ordinary messages, retries and reconnects under the same workload and deployment assumptions. At the evidence cutoff QSL has no measured end-to-end linkability bound for that composition. [Experiment scope][webreceipt] · [Public project status][status] · [Metadata threat model][meta]

## What the evidence establishes

The published ProVerif analysis models an authenticated session with ideal primitives and specified compromises. Q3 and Q4 examine secrecy after a fresh PQ contribution when classical DH secrets and a prior root snapshot are exposed. Q5 examines a fresh DH contribution when the modeled KEM decapsulation key and prior root snapshot are exposed. The negative controls expose pre-heal traffic under the modeled compromise. One extension with two successive root-advancing DH boundaries did not terminate. The result applies to the stated queries and schedules. Concrete Rust behavior, denial of service and recovery from persistent endpoint control require different evidence. [Composition report, queries and limits][sym] · [Recorded formal jobs][formalci]

The public CI history also records Suite-2 vector execution and separate Linux and macOS qsc jobs at the cited protocol revision. Those jobs give a reviewer specific source, workloads and outcomes to inspect. Qualification of the vault, ordinary Desktop exchange over KP, measurements of metadata leakage and independent human security review remain open. The [claim-to-evidence register](claim-to-evidence.md) gives the shortest route from each selected conclusion to its primary artifact. [Suite-2 CI][suiteci] · [Linux][linci] · [macOS][macci] · [External reviewer package][package]

[stack]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/6b5e5a854dffd77d557608a529b588ed25a95441/docs/governance/evidence/NA-0640_as_built.md
[stacktest]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/6b5e5a854dffd77d557608a529b588ed25a95441/qsl/qsl-client/qsc/tests/NA_0640_full_stack_e2e.rs
[d]: https://github.com/QuantumShieldLabs/qsl-desktop/blob/b4abe3e2638f4e1e2e23d73a133e037894c889aa/README.md
[c3]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/canonical/DOC-CAN-003_QSP_Suite-2_True_Triple_Ratchet_v5.0.0_DRAFT.md
[c4]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/canonical/DOC-CAN-004_QSP_SCKA_Sparse_Continuous_Key_Agreement_v1.0.0_DRAFT.md
[plan]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/ops/PLAN_QSL_successor_rev3.md
[proto]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/README.md
[dpin]: https://github.com/QuantumShieldLabs/qsl-desktop/blob/b4abe3e2638f4e1e2e23d73a133e037894c889aa/src-tauri/Cargo.toml
[s]: https://github.com/QuantumShieldLabs/qsl-server/blob/8e87a4b7c7609f0514260e2820505e1e73e4098b/README.md
[a]: https://github.com/QuantumShieldLabs/qsl-attachments/blob/fb284adf08618cc5755bd9cdd2f642bd7fa41e22/README.md
[ready]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/public/RELEASE_READINESS_EVIDENCE_MAP.md
[package]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/public/EXTERNAL_REVIEW_PACKAGE.md
[meta]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/privacy/DOC-G5-001_Metadata_Threat_Model_v1.0.0_DRAFT.md
[deploy]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/audit/THREAT_MODEL_DEPLOYMENT_AND_CONTACT_GRAPH.md
[webreceipt]: https://quantumshieldlabs.org/technology/delivery-receipts/
[hand]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/qsl/qsl-client/qsc/src/handshake/mod.rs
[est]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/tools/refimpl/quantumshield_refimpl/src/suite2/establish.rs
[arith]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/tools/refimpl/quantumshield_refimpl/src/suite2/ratchet.rs#L295-L315
[stdkmac]: https://csrc.nist.gov/pubs/sp/800/185/final
[advec]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/inputs/suite2/vectors/qshield_suite2_transcript_vectors_v1.json
[mk]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/inputs/suite2/vectors/qshield_suite2_mk_hybrid_vectors_v1.json
[suiteci]: https://github.com/QuantumShieldLabs/qsl-protocol/actions/runs/46123867560
[initvec]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/inputs/suite2/vectors/qshield_suite2_establish_vectors_v1.json
[reseed]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/inputs/suite2/vectors/qshield_suite2_pq_reseed_vectors_v1.json
[rat]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/tools/refimpl/quantumshield_refimpl/src/suite2/ratchet.rs
[sym]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/design/DOC-G4-002_Suite2_DH_PQ_Composition_Symbolic_Analysis_ProVerif_v0.1.0_DRAFT.md
[ooo]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/inputs/suite2/vectors/qshield_suite2_ooo_replay_vectors_v1.json
[oooev]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/governance/evidence/NA-0243_skipped_key_decrypt_no_mutation_audit.md
[k7]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/ops/contracts/C07_rollback_and_durability.md
[k4]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/ops/contracts/C04_ownership_and_accounting.md
[pvault]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/qsl/qsl-client/qsc/src/vault/mod.rs
[status]: https://quantumshieldlabs.org/progress/
[k1]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/ops/contracts/C01_versions_and_boundaries.md
[sstore]: https://github.com/QuantumShieldLabs/qsl-server/blob/8e87a4b7c7609f0514260e2820505e1e73e4098b/src/store.rs
[leasetest]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/governance/evidence/NA-0770_as_built.md
[k5]: https://github.com/QuantumShieldLabs/qsl-protocol/blob/4092efddf01d5c343b830f90117e56da97470621/docs/ops/contracts/C05_dispatcher_and_gui.md
[mix]: https://katzenpost.network/docs/threat_model/
[ph]: https://katzenpost.network/docs/specs/pigeonhole/
[mixpaper]: https://arxiv.org/abs/2501.02933
[formalci]: https://github.com/QuantumShieldLabs/qsl-protocol/actions/runs/46123867594
[linci]: https://github.com/QuantumShieldLabs/qsl-protocol/actions/runs/46123867628
[macci]: https://github.com/QuantumShieldLabs/qsl-protocol/actions/runs/46123867688
