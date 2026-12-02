#![cfg(feature = "stdcrypto")]

use quantumshield_refimpl::crypto::stdcrypto::{StdCrypto, StdEd25519};
use quantumshield_refimpl::crypto::traits::{SigEd25519, X25519Dh, X25519Priv, X25519Pub};

fn bytes32(value: &str) -> [u8; 32] {
    let mut bytes = [0; 32];
    hex::decode_to_slice(value, &mut bytes).expect("32-byte RFC test vector");
    bytes
}

#[test]
fn ed25519_matches_rfc8032_section_7_1_test_1() {
    let seed = bytes32("9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60");
    let public = bytes32("d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a");
    let signature = hex::decode(concat!(
        "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e06522490155",
        "5fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b"
    ))
    .unwrap();

    assert_eq!(StdEd25519.sign(&seed, b""), signature);
    assert!(StdEd25519.verify(&public, b"", &signature));
    assert!(!StdEd25519.verify(&public, b"changed", &signature));
}

#[test]
fn x25519_matches_rfc7748_section_6_1_in_both_directions() {
    let alice_secret = X25519Priv(bytes32(
        "77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a",
    ));
    let alice_public = X25519Pub(bytes32(
        "8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a",
    ));
    let bob_secret = X25519Priv(bytes32(
        "5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb",
    ));
    let bob_public = X25519Pub(bytes32(
        "de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f",
    ));
    let shared = bytes32("4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742");

    assert_eq!(StdCrypto.dh(&alice_secret, &bob_public), shared);
    assert_eq!(StdCrypto.dh(&bob_secret, &alice_public), shared);
}
