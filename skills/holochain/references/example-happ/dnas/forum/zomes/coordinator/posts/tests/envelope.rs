use hdk::prelude::XSalsa20Poly1305KeyRef;
use holochain::sweettest::*;
use posts::envelope::*;
use std::path::Path;

async fn one_agent() -> (SweetConductor, SweetZome) {
    let mut conductor = SweetConductor::standard().await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/forum.dna");
    let dna_file = SweetDnaFile::from_bundle(&dna_path).await.unwrap();
    let app = conductor.setup_app("test-app", &[dna_file]).await.unwrap();
    let zome = app.cells()[0].zome("posts");
    (conductor, zome)
}

// 20 KB: well over the 8 KiB lair frame, the size that makes direct secretbox fail.
fn photo() -> Vec<u8> {
    (0..20_000u32).map(|i| (i % 251) as u8).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn content_over_the_lair_frame_round_trips() {
    let (conductor, zome) = one_agent().await;
    let key_ref: XSalsa20Poly1305KeyRef = conductor.call(&zome, "create_envelope_key", ()).await;
    let plaintext = photo();

    let envelope: Envelope = conductor
        .call(
            &zome,
            "seal_envelope",
            SealInput {
                key_ref: key_ref.clone(),
                plaintext: plaintext.clone(),
            },
        )
        .await;

    assert_ne!(envelope.ciphertext, plaintext);
    // The AEAD tag adds 16 bytes and nothing else.
    assert_eq!(envelope.ciphertext.len(), plaintext.len() + 16);

    let opened: Vec<u8> = conductor
        .call(&zome, "open_envelope", OpenInput { key_ref, envelope })
        .await;
    assert_eq!(opened, plaintext);
}

#[tokio::test(flavor = "multi_thread")]
async fn each_seal_uses_a_fresh_key_and_nonce() {
    let (conductor, zome) = one_agent().await;
    let key_ref: XSalsa20Poly1305KeyRef = conductor.call(&zome, "create_envelope_key", ()).await;
    let seal = || SealInput {
        key_ref: key_ref.clone(),
        plaintext: b"the same content".to_vec(),
    };

    let first: Envelope = conductor.call(&zome, "seal_envelope", seal()).await;
    let second: Envelope = conductor.call(&zome, "seal_envelope", seal()).await;

    assert_ne!(first.nonce, second.nonce);
    assert_ne!(first.ciphertext, second.ciphertext);
    assert_ne!(first.wrapped_key, second.wrapped_key);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_tampered_ciphertext_is_refused() {
    let (conductor, zome) = one_agent().await;
    let key_ref: XSalsa20Poly1305KeyRef = conductor.call(&zome, "create_envelope_key", ()).await;

    let mut envelope: Envelope = conductor
        .call(
            &zome,
            "seal_envelope",
            SealInput {
                key_ref: key_ref.clone(),
                plaintext: photo(),
            },
        )
        .await;
    envelope.ciphertext[0] ^= 1;

    let result = conductor
        .call_fallible::<_, Vec<u8>>(&zome, "open_envelope", OpenInput { key_ref, envelope })
        .await;
    let error = format!("{:?}", result.expect_err("a flipped bit must not open"));
    assert!(error.contains("did not authenticate"), "{error}");
}

#[tokio::test(flavor = "multi_thread")]
async fn another_agents_keystore_cannot_open_it() {
    let (alice, alice_zome) = one_agent().await;
    let (bob, bob_zome) = one_agent().await;
    let key_ref: XSalsa20Poly1305KeyRef = alice.call(&alice_zome, "create_envelope_key", ()).await;

    let envelope: Envelope = alice
        .call(
            &alice_zome,
            "seal_envelope",
            SealInput {
                key_ref: key_ref.clone(),
                plaintext: photo(),
            },
        )
        .await;

    // Bob holds the envelope and even the key reference, but not the key behind it.
    let result = bob
        .call_fallible::<_, Vec<u8>>(&bob_zome, "open_envelope", OpenInput { key_ref, envelope })
        .await;
    assert!(result.is_err(), "Bob must not open Alice's envelope");
}
