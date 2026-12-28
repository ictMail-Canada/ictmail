// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::OnceLock;

use sha2::{Digest, Sha512};

use crate::Error;
use crate::recovery::{DummyVerifiers, MAX_DUMMIES, SIGNATURE_LEN, VERIFIER_LEN, Verifier, VerifierKey, derive, seeds};

const SEED: [u8; 32] = [0x42; 32];
const CHALLENGE: &[u8] = b"ictMail recovery: kit@example.org at mail.example.org, 2026-12-01T00:00:00Z, nonce 0123456789abcdef";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The key of `SEED` and its signature over `CHALLENGE`, made once: SLH-DSA-SHAKE-256s signing is
/// slow.
fn signed() -> &'static (VerifierKey, Vec<u8>) {
    static SIGNED: OnceLock<(VerifierKey, Vec<u8>)> = OnceLock::new();
    SIGNED.get_or_init(|| {
        let key = derive(&SEED).unwrap();
        let signature = key.sign(CHALLENGE).unwrap();
        (key, signature)
    })
}

#[test]
fn sign_and_verify() {
    let (key, signature) = signed();
    let verifier = key.verifier();
    let bytes = verifier.to_bytes();
    assert_eq!(bytes.len(), VERIFIER_LEN);
    let stored = Verifier::from_bytes(&bytes).unwrap();
    assert_eq!(signature.len(), SIGNATURE_LEN);
    assert_eq!(stored.verify(CHALLENGE, signature), Ok(()));
}

/// The derivation is fixed: the same seed gives the same three FIPS 205 seeds, the same verifier
/// and the same signature (deterministic signing).
#[test]
fn known_answer() {
    let [sk_seed, sk_prf, pk_seed] = seeds(&SEED).unwrap();
    assert_eq!([hex(&*sk_seed), hex(&*sk_prf), hex(&*pk_seed)], [SK_SEED, SK_PRF, PK_SEED]);
    let (key, signature) = signed();
    let verifier = key.verifier().to_bytes();
    // `PK.seed || PK.root`.
    assert_eq!(hex(&verifier[..32]), PK_SEED);
    assert_eq!(hex(&verifier), VERIFIER);
    assert_eq!(hex(&Sha512::digest(signature)[..16]), SIGNATURE_DIGEST);
}

/// The three seeds, worked out independently of this crate: HKDF-SHA-512 (RFC 5869) over Python's
/// standard library, with the labels `"ictMail recovery verifier v1 SLH-DSA-SHAKE-256s "` and
/// `SK.seed`, `SK.prf`, `PK.seed`. `PK.root` follows from them by FIPS 205 `slh_keygen_internal`,
/// which the ACVP keyGen vectors check (`acvp_tests`).
const SK_SEED: &str = "0e49d2611a2be27b995faca6a66055993668dc68aba8b9e4baba8f4a581711b5";
const SK_PRF: &str = "95eaa214a3984b8ba1513cc17135a645ed18ddf3d20c49fab333bd6c60197bd3";
const PK_SEED: &str = "b5974e2b60ecd03a63e2ec45a226e61d8f548a9f6966ba7c9f989136b09d8d58";
const VERIFIER: &str =
    "b5974e2b60ecd03a63e2ec45a226e61d8f548a9f6966ba7c9f989136b09d8d58d559813be1f9fc0eafe6c37c47cd5c68e6f033dd3eb0399b40743ce0f0a5cc81";
const SIGNATURE_DIGEST: &str = "f5e7595b96af4b764b14ac1b97632e99";

#[test]
fn another_key_s_signature_or_a_changed_one_is_refused() {
    let (key, good) = signed();
    let verifier = key.verifier();
    // Another key: verifier of another seed.
    let other = derive(&[0x43; 32]).unwrap().verifier();
    assert_eq!(other.verify(CHALLENGE, good), Err(Error::VerifierSignature));
    // A flipped byte in the randomizer, the FORS part and the hypertree part.
    for at in [0, 31, 32, 5000, 20_000, SIGNATURE_LEN - 1] {
        let mut changed = good.clone();
        changed[at] ^= 1;
        assert_eq!(verifier.verify(CHALLENGE, &changed), Err(Error::VerifierSignature), "byte {at}");
    }
}

#[test]
fn a_changed_challenge_is_refused() {
    let (key, signature) = signed();
    let wrong_address = String::from_utf8(CHALLENGE.to_vec()).unwrap().replace("kit@", "maya@");
    let wrong_host = String::from_utf8(CHALLENGE.to_vec()).unwrap().replace("mail.example.org", "mail.example.net");
    for challenge in [wrong_address.as_bytes(), wrong_host.as_bytes(), b"".as_slice()] {
        assert_eq!(key.verifier().verify(challenge, signature), Err(Error::VerifierSignature));
    }
}

#[test]
fn the_dummies_are_fixed_stable_per_address_and_shaped_like_a_real_one() {
    let secret = [9u8; 32];
    let set = DummyVerifiers::new(&secret, 8).unwrap();
    let again = DummyVerifiers::new(&secret, 8).unwrap();
    assert_eq!(set.pick("nobody@example.org"), again.pick("nobody@example.org"));
    assert_eq!(set.pick("nobody@example.org"), set.pick("nobody@example.org"));
    // Spread over the set: 64 addresses land on more than one of 8.
    let picked: std::collections::HashSet<Vec<u8>> = (0..64).map(|i| set.pick(&format!("n{i}@example.org")).to_vec()).collect();
    assert!(picked.len() > 1 && picked.len() <= 8, "{}", picked.len());
    let one = Verifier::from_bytes(set.pick("nobody@example.org")).unwrap();
    assert_eq!(set.pick("nobody@example.org").len(), VERIFIER_LEN);
    assert_eq!(one.verify(CHALLENGE, &signed().1), Err(Error::VerifierSignature));
    // Another server secret, another set.
    assert_ne!(DummyVerifiers::new(&[10u8; 32], 1).unwrap().pick("x"), DummyVerifiers::new(&secret, 1).unwrap().pick("x"));
    assert_eq!(DummyVerifiers::new(&[9u8; 16], 8).unwrap_err(), Error::VerifierFormat);
    assert_eq!(DummyVerifiers::new(&secret, 0).unwrap_err(), Error::VerifierFormat);
    assert_eq!(DummyVerifiers::new(&secret, MAX_DUMMIES + 1).unwrap_err(), Error::VerifierFormat);
    // The largest set is quick to make: no key is made.
    assert_eq!(DummyVerifiers::new(&secret, MAX_DUMMIES).unwrap().pick("x").len(), VERIFIER_LEN);
}

#[test]
fn malformed_input_is_refused() {
    assert_eq!(derive(&[1; 31]).unwrap_err(), Error::VerifierFormat);
    assert_eq!(Verifier::from_bytes(&[0; VERIFIER_LEN - 1]).unwrap_err(), Error::VerifierFormat);
    assert_eq!(Verifier::from_bytes(&[0; VERIFIER_LEN + 1]).unwrap_err(), Error::VerifierFormat);
    let (key, signature) = signed();
    assert_eq!(key.verifier().verify(CHALLENGE, &signature[1..]), Err(Error::VerifierFormat));
    let mut longer = signature.clone();
    longer.push(0);
    assert_eq!(key.verifier().verify(CHALLENGE, &longer), Err(Error::VerifierFormat));
    assert_eq!(key.verifier().verify(CHALLENGE, &[0; SIGNATURE_LEN]), Err(Error::VerifierSignature));
    for at in (0..VERIFIER_LEN).step_by(7) {
        let mut bytes = key.verifier().to_bytes();
        bytes[at] ^= 0xff;
        let v = Verifier::from_bytes(&bytes).unwrap();
        assert_eq!(v.verify(CHALLENGE, signature), Err(Error::VerifierSignature), "byte {at}");
    }
}
