use crate::{Upstream, User, Users, WORLD_ADDRESS};
use sha1::{Digest, Sha1};
use std::net::Ipv4Addr;
use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};
use wow_login_messages::all::{
    CMD_AUTH_LOGON_CHALLENGE_Client, Locale, Os, Platform, ProtocolVersion, Version,
};
use wow_login_messages::errors::ExpectedOpcodeError;
use wow_login_messages::helper::{
    tokio_expect_client_message, tokio_expect_server_message, tokio_read_initial_message,
    InitialMessage,
};
use wow_login_messages::version_2::{
    CMD_REALM_LIST_Client, CMD_REALM_LIST_Server, Realm, RealmFlag, RealmType,
};
use wow_login_messages::Message;
use wow_srp::client::SrpClientChallenge;
use wow_srp::normalized_string::NormalizedString;
use wow_srp::server::{SrpProof, SrpVerifier};
use wow_srp::{PublicKey, GENERATOR, LARGE_SAFE_PRIME_LITTLE_ENDIAN};

pub async fn auth(users: Users, upstream: Arc<String>) {
    let listener = TcpListener::bind("0.0.0.0:3725").await.unwrap();

    loop {
        let (stream, _) = listener.accept().await.unwrap();

        tokio::spawn(handle(stream, users.clone(), upstream.clone()));
    }
}

async fn handle(mut stream: TcpStream, users: Users, upstream: Arc<String>) {
    let l = match tokio_read_initial_message(&mut stream).await {
        Ok(InitialMessage::Logon(l)) => l,
        Ok(InitialMessage::Reconnect(_)) => {
            println!("reconnect is not supported");
            return;
        }
        Err(e) => {
            match e {
                ExpectedOpcodeError::Opcode(o) => println!("invalid opcode {o}"),
                ExpectedOpcodeError::Parse(e) => println!("parse error {e:#?}"),
                ExpectedOpcodeError::Io(e) => println!("io error {e:#?}"),
            }
            return;
        }
    };

    match l.protocol_version {
        ProtocolVersion::Two => {
            use wow_login_messages::version_2::*;
            let p = get_proof(&l.account_name);
            CMD_AUTH_LOGON_CHALLENGE_Server::Success {
                server_public_key: *p.server_public_key(),
                generator: vec![GENERATOR],
                large_safe_prime: LARGE_SAFE_PRIME_LITTLE_ENDIAN.into(),
                salt: *p.salt(),
                crc_salt: [0; 16],
            }
            .tokio_write(&mut stream)
            .await
            .unwrap();

            let c = tokio_expect_client_message::<CMD_AUTH_LOGON_PROOF_Client, _>(&mut stream)
                .await
                .unwrap();
            let (server, server_proof) = p
                .into_server(
                    PublicKey::from_le_bytes(c.client_public_key).unwrap(),
                    c.client_proof,
                )
                .unwrap();
            let Some(upstream) = connect_upstream(&upstream, &l).await else {
                return;
            };
            CMD_AUTH_LOGON_PROOF_Server::Success {
                server_proof,
                hardware_survey_id: 0,
            }
            .tokio_write(&mut stream)
            .await
            .unwrap();
            users
                .lock()
                .unwrap()
                .insert(l.account_name, User { server, upstream });
        }
        ProtocolVersion::Three => {
            use wow_login_messages::version_3::*;
            let p = get_proof(&l.account_name);
            CMD_AUTH_LOGON_CHALLENGE_Server::Success {
                server_public_key: *p.server_public_key(),
                generator: vec![GENERATOR],
                large_safe_prime: LARGE_SAFE_PRIME_LITTLE_ENDIAN.into(),
                salt: *p.salt(),
                crc_salt: [0; 16],
                security_flag: CMD_AUTH_LOGON_CHALLENGE_Server_SecurityFlag::None,
            }
            .tokio_write(&mut stream)
            .await
            .unwrap();

            let c = tokio_expect_client_message::<CMD_AUTH_LOGON_PROOF_Client, _>(&mut stream)
                .await
                .unwrap();
            let (server, server_proof) = p
                .into_server(
                    PublicKey::from_le_bytes(c.client_public_key).unwrap(),
                    c.client_proof,
                )
                .unwrap();
            let Some(upstream) = connect_upstream(&upstream, &l).await else {
                return;
            };
            CMD_AUTH_LOGON_PROOF_Server::Success {
                server_proof,
                hardware_survey_id: 0,
            }
            .tokio_write(&mut stream)
            .await
            .unwrap();
            users
                .lock()
                .unwrap()
                .insert(l.account_name, User { server, upstream });
        }
        v => {
            println!("unsupported protocol version {v}");
            return;
        }
    }

    // The realm list is answered locally, pointing at this passthrough's world server
    while (tokio_expect_client_message::<CMD_REALM_LIST_Client, _>(&mut stream).await).is_ok() {
        CMD_REALM_LIST_Server {
            realms: vec![Realm {
                realm_type: RealmType::PlayerVsEnvironment,
                flag: RealmFlag::empty(),
                name: "Passthrough".to_string(),
                address: WORLD_ADDRESS.to_string(),
                population: Default::default(),
                number_of_characters_on_realm: 0,
                category: Default::default(),
                realm_id: 0,
            }],
        }
        .tokio_write(&mut stream)
        .await
        .unwrap();
    }
}

fn get_proof(username: &str) -> SrpProof {
    let password = NormalizedString::new(username).unwrap();
    let username = NormalizedString::new(username).unwrap();
    SrpVerifier::from_username_and_password(username, password).into_proof()
}

/// Logs into the real auth server with the username as the password.
async fn connect_upstream(address: &str, l: &CMD_AUTH_LOGON_CHALLENGE_Client) -> Option<Upstream> {
    use wow_login_messages::version_3::*;

    let mut stream = match TcpStream::connect(address).await {
        Ok(s) => s,
        Err(e) => {
            println!("unable to connect to upstream auth server {address}: {e}");
            return None;
        }
    };

    CMD_AUTH_LOGON_CHALLENGE_Client {
        protocol_version: ProtocolVersion::Three,
        version: Version {
            major: 1,
            minor: 12,
            patch: 1,
            build: 5875,
        },
        platform: Platform::X86,
        os: Os::Windows,
        locale: Locale::EnGb,
        utc_timezone_offset: 180,
        client_ip_address: Ipv4Addr::LOCALHOST,
        account_name: l.account_name.clone(),
    }
    .tokio_write(&mut stream)
    .await
    .unwrap();

    let s = tokio_expect_server_message::<CMD_AUTH_LOGON_CHALLENGE_Server, _>(&mut stream)
        .await
        .unwrap();
    let CMD_AUTH_LOGON_CHALLENGE_Server::Success {
        generator,
        large_safe_prime,
        salt,
        server_public_key,
        ..
    } = s
    else {
        println!("upstream rejected logon challenge");
        return None;
    };

    let c = SrpClientChallenge::new(
        NormalizedString::new(&l.account_name).unwrap(),
        NormalizedString::new(&l.account_name).unwrap(),
        generator[0],
        large_safe_prime.try_into().unwrap(),
        PublicKey::from_le_bytes(server_public_key).unwrap(),
        salt,
    );

    CMD_AUTH_LOGON_PROOF_Client {
        client_public_key: *c.client_public_key(),
        client_proof: *c.client_proof(),
        crc_hash: crc_hash(c.client_public_key()),
        telemetry_keys: vec![],
        security_flag: CMD_AUTH_LOGON_PROOF_Client_SecurityFlag::None,
    }
    .tokio_write(&mut stream)
    .await
    .unwrap();

    let s = tokio_expect_server_message::<CMD_AUTH_LOGON_PROOF_Server, _>(&mut stream)
        .await
        .unwrap();
    let CMD_AUTH_LOGON_PROOF_Server::Success { server_proof, .. } = s else {
        println!("upstream rejected logon proof");
        return None;
    };
    let c = c.verify_server_proof(server_proof).unwrap();

    CMD_REALM_LIST_Client {}
        .tokio_write(&mut stream)
        .await
        .unwrap();
    let realms = tokio_expect_server_message::<CMD_REALM_LIST_Server, _>(&mut stream)
        .await
        .unwrap();
    let realm = realms.realms.first()?;

    Some(Upstream {
        session_key: *c.session_key(),
        world_address: realm.address.clone(),
        realm_id: realm.realm_id,
    })
}

/// vmangos only checks `SHA1(client_public_key || integrity_hash)`, where `integrity_hash`
/// is the hardcoded value for the 1.12.1 (5875) Windows x86 client from its `allowed_clients` table.
fn crc_hash(client_public_key: &[u8; 32]) -> [u8; 20] {
    const INTEGRITY_HASH_5875_WIN_X86: [u8; 20] = [
        0x95, 0xED, 0xB2, 0x7C, 0x78, 0x23, 0xB3, 0x63, 0xCB, 0xDD, 0xAB, 0x56, 0xA3, 0x92, 0xE7,
        0xCB, 0x73, 0xFC, 0xCA, 0x20,
    ];

    let mut data = client_public_key.to_vec();
    data.extend_from_slice(&INTEGRITY_HASH_5875_WIN_X86);
    Sha1::digest(&data).into()
}
