//! Identity proof of possession for the native handshake.
//!
//! A connecting peer authenticates by signing a value bound to the live QUIC/TLS
//! session (the TLS exporter "channel binding") with its Ed25519 identity key. The
//! receiver verifies the signature against the public key the peer claims in its
//! `Hello`. Because the proof is bound to this session's channel binding, a peer
//! cannot be impersonated by merely claiming a public key, and a captured proof
//! cannot be relayed onto a different connection.

use ed25519_dalek::{Signature, VerifyingKey};
use nightbridge_core::identity::Keypair;

use crate::dto::{Hello, PROTOCOL_VERSION};
use crate::{NativeError, Result};

/// Domain-separation context mixed into every native identity proof.
///
/// v2 signs the whole `Hello` transcript (version, nonce, extensions), not just
/// the public key, so a tampered or downgraded negotiation fails the proof (M-1).
const IDENTITY_PROOF_CONTEXT: &[u8] = b"nightbridge-native-identity-proof-v2";

/// TLS exporter label used to derive the channel binding for the identity proof.
pub const CHANNEL_BINDING_LABEL: &[u8] = b"nightbridge native identity proof v1";

/// Length in bytes of the channel-binding value exported from the QUIC/TLS session.
pub const CHANNEL_BINDING_LEN: usize = 32;

/// Length in bytes of a random session/pairing nonce.
pub const SESSION_NONCE_LEN: usize = 32;

/// Generate a fresh random session nonce from the OS CSPRNG.
///
/// Used as the `HelloAck` pairing nonce so the short authentication string
/// derived during pairing is unpredictable per session.
pub fn random_session_nonce() -> Vec<u8> {
    use rand::RngCore;
    let mut nonce = vec![0_u8; SESSION_NONCE_LEN];
    rand::rngs::OsRng.fill_bytes(&mut nonce);
    nonce
}

/// Build the bytes a peer signs to prove possession of `hello.pubkey`: every
/// negotiated `Hello` field except the proof itself, bound to this session's
/// `channel_binding`. Variable-length fields are length-prefixed so distinct
/// transcripts cannot encode to the same bytes.
pub fn hello_transcript(hello: &Hello, channel_binding: &[u8]) -> Vec<u8> {
    fn put(message: &mut Vec<u8>, bytes: &[u8]) {
        message.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
        message.extend_from_slice(bytes);
    }

    let mut message = Vec::new();
    message.extend_from_slice(IDENTITY_PROOF_CONTEXT);
    put(&mut message, channel_binding);
    message.extend_from_slice(&hello.protocol_version.to_be_bytes());
    message.extend_from_slice(&hello.pubkey);
    put(&mut message, &hello.nonce);
    message.extend_from_slice(&(hello.extensions.len() as u32).to_be_bytes());
    for extension in &hello.extensions {
        put(&mut message, extension.as_bytes());
    }
    message
}

/// Build a `Hello` that carries an identity proof over its own transcript, bound
/// to `channel_binding`.
pub fn build_authenticated_hello(
    keypair: &Keypair,
    alias: String,
    nonce: Vec<u8>,
    extensions: Vec<String>,
    channel_binding: &[u8],
) -> Hello {
    let mut hello = Hello {
        protocol_version: PROTOCOL_VERSION,
        alias,
        pubkey: keypair.public_bytes(),
        nonce,
        extensions,
        identity_proof: Vec::new(),
    };
    hello.identity_proof =
        keypair.sign(&hello_transcript(&hello, channel_binding)).to_bytes().to_vec();
    hello
}

/// Verify that a received `Hello` speaks this protocol version and proves
/// possession of its claimed public key over its whole transcript for this
/// session's `channel_binding`. Reject before granting any trust.
pub fn authenticate_hello(hello: &Hello, channel_binding: &[u8]) -> Result<()> {
    if hello.protocol_version != PROTOCOL_VERSION {
        return Err(NativeError::Protocol(format!(
            "unsupported native protocol version {}",
            hello.protocol_version
        )));
    }
    let signature = Signature::from_slice(&hello.identity_proof).map_err(|error| {
        NativeError::Crypto(format!("invalid identity proof signature: {error}"))
    })?;
    let verifying_key = VerifyingKey::from_bytes(&hello.pubkey)
        .map_err(|error| NativeError::Crypto(format!("invalid peer public key: {error}")))?;
    verifying_key.verify_strict(&hello_transcript(hello, channel_binding), &signature).map_err(
        |error| NativeError::Crypto(format!("identity proof verification failed: {error}")),
    )
}

/// Derive the identity-proof channel binding from a live QUIC/TLS connection.
///
/// Both endpoints of a QUIC connection export identical keying material for the
/// same label, so the sender's proof binds to a value the receiver reproduces.
pub fn connection_channel_binding(
    connection: &quinn::Connection,
) -> Result<[u8; CHANNEL_BINDING_LEN]> {
    let mut binding = [0_u8; CHANNEL_BINDING_LEN];
    connection.export_keying_material(&mut binding, CHANNEL_BINDING_LABEL, &[]).map_err(|_| {
        NativeError::Crypto("failed to export channel binding from QUIC session".to_string())
    })?;
    Ok(binding)
}

#[cfg(test)]
mod tests {
    use nightbridge_core::identity::Keypair;

    use super::{authenticate_hello, build_authenticated_hello, random_session_nonce};
    use crate::dto::{default_extensions, Hello, EXT_ZSTD_V1};

    const BINDING: [u8; 32] = [5_u8; 32];

    fn hello(keypair: &Keypair) -> Hello {
        build_authenticated_hello(
            keypair,
            "nas".to_string(),
            b"session-nonce".to_vec(),
            default_extensions(),
            &BINDING,
        )
    }

    #[test]
    fn accepts_hello_signed_by_its_key_under_its_binding() {
        let keypair = Keypair::generate();
        let hello = hello(&keypair);

        assert_eq!(hello.pubkey, keypair.public_bytes());
        assert!(authenticate_hello(&hello, &BINDING).is_ok());
    }

    #[test]
    fn rejects_hello_claiming_a_different_key() {
        // The attacker signs with their own key but claims the victim's public key.
        let victim = Keypair::generate();
        let mut forged = hello(&Keypair::generate());
        forged.pubkey = victim.public_bytes();

        assert!(authenticate_hello(&forged, &BINDING).is_err());
    }

    #[test]
    fn rejects_hello_replayed_on_a_different_channel() {
        // A relay that replays this Hello on its own session has a different binding.
        let hello = hello(&Keypair::generate());

        assert!(authenticate_hello(&hello, &[6_u8; 32]).is_err());
    }

    #[test]
    fn rejects_tampered_extensions() {
        // M-1: stripping or adding extensions in transit must break the proof.
        let keypair = Keypair::generate();
        let mut stripped = hello(&keypair);
        stripped.extensions.pop();
        let mut added = hello(&keypair);
        added.extensions.push(EXT_ZSTD_V1.to_string());

        assert!(authenticate_hello(&stripped, &BINDING).is_err());
        assert!(authenticate_hello(&added, &BINDING).is_err());
    }

    #[test]
    fn rejects_tampered_nonce() {
        let mut hello = hello(&Keypair::generate());
        hello.nonce = b"other-nonce".to_vec();

        assert!(authenticate_hello(&hello, &BINDING).is_err());
    }

    #[test]
    fn rejects_other_protocol_version_even_with_valid_signature() {
        // M-1: a downgraded version is refused, not just one with a bad signature.
        let keypair = Keypair::generate();
        let mut hello = hello(&keypair);
        hello.protocol_version += 1;
        hello.identity_proof =
            keypair.sign(&super::hello_transcript(&hello, &BINDING)).to_bytes().to_vec();

        let error = authenticate_hello(&hello, &BINDING).unwrap_err();
        assert!(error.to_string().contains("unsupported native protocol version"));
    }

    #[test]
    fn extension_boundaries_are_unambiguous() {
        // ["ab", "c"] and ["a", "bc"] must not produce the same transcript.
        let keypair = Keypair::generate();
        let mut first = hello(&keypair);
        first.extensions = vec!["ab".to_string(), "c".to_string()];
        let mut second = first.clone();
        second.extensions = vec!["a".to_string(), "bc".to_string()];

        assert_ne!(
            super::hello_transcript(&first, &BINDING),
            super::hello_transcript(&second, &BINDING)
        );
    }

    #[test]
    fn rejects_malformed_signature_and_public_key_bytes() {
        let keypair = Keypair::generate();
        let mut short_sig = hello(&keypair);
        short_sig.identity_proof = vec![0_u8; 10];
        // A public key that is not a valid Ed25519 point must be rejected, not panic.
        let mut bad_key = hello(&keypair);
        bad_key.pubkey = [0xff_u8; 32];

        assert!(authenticate_hello(&short_sig, &BINDING).is_err());
        assert!(authenticate_hello(&bad_key, &BINDING).is_err());
    }

    #[test]
    fn session_nonce_is_nonempty_and_unpredictable() {
        let first = random_session_nonce();
        let second = random_session_nonce();

        assert!(!first.is_empty());
        // Two random 32-byte nonces colliding is cryptographically negligible.
        assert_ne!(first, second);
    }
}
