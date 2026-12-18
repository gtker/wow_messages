use crate::wowm_tests::WowmTests;
use crate::Users;
use tokio::io::AsyncReadExt;
use tokio::net::{TcpListener, TcpStream};
use wow_srp::normalized_string::NormalizedString;
use wow_srp::vanilla_header::{DecrypterHalf, ProofSeed};
use wow_world_messages::errors::ExpectedOpcodeError;
use wow_world_messages::vanilla::opcodes::{ClientOpcodeMessage, ServerOpcodeMessage};
use wow_world_messages::vanilla::{
    tokio_expect_client_message, tokio_expect_server_message, ClientMessage, ServerMessage,
    CMSG_AUTH_SESSION, SMSG_AUTH_CHALLENGE,
};

pub async fn world(users: Users, tests: WowmTests) {
    let listener = TcpListener::bind("0.0.0.0:8086").await.unwrap();

    loop {
        let (stream, _) = listener.accept().await.unwrap();

        tokio::spawn(handle(stream, users.clone(), tests.clone()));
    }
}

async fn handle(client: TcpStream, users: Users, tests: WowmTests) {
    if let Err(e) = passthrough(client, users, tests).await {
        println!("connection ended: {e}");
    }
}

async fn passthrough(mut client: TcpStream, users: Users, tests: WowmTests) -> Result<(), String> {
    // Act as the server towards the client
    let seed = ProofSeed::new();
    SMSG_AUTH_CHALLENGE {
        server_seed: seed.seed(),
    }
    .tokio_write_unencrypted_server(&mut client)
    .await
    .map_err(|e| e.to_string())?;

    let c = tokio_expect_client_message::<CMSG_AUTH_SESSION, _>(&mut client)
        .await
        .map_err(|e| format!("CMSG_AUTH_SESSION: {e:?}"))?;

    let (server_key, upstream_key, upstream_address, realm_id) = {
        let users = users.lock().unwrap();
        let user = users.get(&c.username).ok_or("unknown user")?;
        (
            *user.server.session_key(),
            user.upstream.session_key,
            user.upstream.world_address.clone(),
            user.upstream.realm_id,
        )
    };

    let (mut server_enc, mut server_dec) = seed
        .into_server_header_crypto(
            &NormalizedString::new(&c.username).unwrap(),
            server_key,
            c.client_proof,
            c.client_seed,
        )
        .map_err(|e| format!("{e:?}"))?
        .split();

    // Act as the client towards the real server, using the same username
    let mut upstream = TcpStream::connect(&upstream_address)
        .await
        .map_err(|e| format!("upstream world {upstream_address}: {e}"))?;
    let s = tokio_expect_server_message::<SMSG_AUTH_CHALLENGE, _>(&mut upstream)
        .await
        .map_err(|e| format!("upstream SMSG_AUTH_CHALLENGE: {e:?}"))?;

    let upstream_seed = ProofSeed::new();
    let seed_value = upstream_seed.seed();
    let (client_proof, client_crypto) = upstream_seed.into_client_header_crypto(
        &NormalizedString::new(&c.username).unwrap(),
        upstream_key,
        s.server_seed,
    );

    CMSG_AUTH_SESSION {
        server_id: realm_id as u32,
        client_seed: seed_value,
        client_proof,
        ..c
    }
    .tokio_write_unencrypted_client(&mut upstream)
    .await
    .map_err(|e| e.to_string())?;

    let (mut client_enc, mut client_dec) = client_crypto.split();
    let (mut client_r, mut client_w) = client.into_split();
    let (mut upstream_r, mut upstream_w) = upstream.into_split();

    let to_upstream = async {
        loop {
            let m = read_client_message(&mut client_r, &mut server_dec).await?;
            println!("C -> S {m}");
            tests
                .lock()
                .unwrap()
                .add_if_missing(m.message_name(), || m.to_test_case_string());
            m.tokio_write_encrypted_client(&mut upstream_w, &mut client_enc)
                .await
                .map_err(|e| e.to_string())?;
        }
    };

    let to_client = async {
        loop {
            let m = read_server_message(&mut upstream_r, &mut client_dec).await?;
            println!("S -> C {m}");
            tests
                .lock()
                .unwrap()
                .add_if_missing(m.message_name(), || m.to_test_case_string());
            m.tokio_write_encrypted_server(&mut client_w, &mut server_enc)
                .await
                .map_err(|e| e.to_string())?;
        }
    };

    tokio::select! {
        r = to_upstream => r,
        r = to_client => r,
    }
}

/// Reads and decrypts a whole client message, printing the full decrypted bytes
/// (header and body) if it fails to parse.
async fn read_client_message<R: AsyncReadExt + Unpin + Send>(
    mut r: R,
    d: &mut DecrypterHalf,
) -> Result<ClientOpcodeMessage, String> {
    let mut header = [0_u8; 6];
    r.read_exact(&mut header)
        .await
        .map_err(|e| format!("unable to read client message header: {e}"))?;
    let h = d.decrypt_client_header(header);

    let mut body = vec![0; h.size.saturating_sub(4) as usize];
    r.read_exact(&mut body).await.map_err(|e| {
        format!(
            "unable to read client message body: {e}\nheader (decrypted): size {} opcode {:#06X}",
            h.size, h.opcode
        )
    })?;

    let mut frame = h.size.to_be_bytes().to_vec();
    frame.extend_from_slice(&h.opcode.to_le_bytes());
    frame.extend_from_slice(&body);

    let m = ClientOpcodeMessage::tokio_read_unencrypted(&frame[..])
        .await
        .map_err(|e| describe_failure("client", &e, &frame, 6))?;

    // Compression output is not guaranteed to match the original bytes
    if matches!(
        m,
        ClientOpcodeMessage::CMSG_GMTICKET_CREATE(_)
            | ClientOpcodeMessage::CMSG_UPDATE_ACCOUNT_DATA(_)
    ) {
        return Ok(m);
    }

    let mut written = Vec::new();
    m.tokio_write_unencrypted_client(&mut written)
        .await
        .map_err(|e| e.to_string())?;
    if written != frame {
        let reparsed = ClientOpcodeMessage::tokio_read_unencrypted(&written[..]).await;
        return Err(identical_error(
            "client",
            m.message_name(),
            m.to_test_case_string(),
            &m,
            &reparsed,
            &written,
            &frame,
            6,
        ));
    }

    Ok(m)
}

/// Reads and decrypts a whole server message, printing the full decrypted bytes
/// (header and body) if it fails to parse.
async fn read_server_message<R: AsyncReadExt + Unpin + Send>(
    mut r: R,
    d: &mut DecrypterHalf,
) -> Result<ServerOpcodeMessage, String> {
    let mut header = [0_u8; 4];
    r.read_exact(&mut header)
        .await
        .map_err(|e| format!("unable to read server message header: {e}"))?;
    let h = d.decrypt_server_header(header);

    let mut body = vec![0; h.size.saturating_sub(2) as usize];
    r.read_exact(&mut body).await.map_err(|e| {
        format!(
            "unable to read server message body: {e}\nheader (decrypted): size {} opcode {:#06X}",
            h.size, h.opcode
        )
    })?;

    let mut frame = h.size.to_be_bytes().to_vec();
    frame.extend_from_slice(&h.opcode.to_le_bytes());
    frame.extend_from_slice(&body);

    let m = ServerOpcodeMessage::tokio_read_unencrypted(&frame[..])
        .await
        .map_err(|e| describe_failure("server", &e, &frame, 4))?;

    // Compression output is not guaranteed to match the original bytes
    if !matches!(
        m,
        ServerOpcodeMessage::SMSG_COMPRESSED_MOVES(_)
            | ServerOpcodeMessage::SMSG_COMPRESSED_UPDATE_OBJECT(_)
    ) {
        let mut written = Vec::new();
        m.tokio_write_unencrypted_server(&mut written)
            .await
            .map_err(|e| e.to_string())?;
        if written != frame {
            let reparsed = ServerOpcodeMessage::tokio_read_unencrypted(&written[..]).await;
            return Err(identical_error(
                "server",
                m.message_name(),
                m.to_test_case_string(),
                &m,
                &reparsed,
                &written,
                &frame,
                4,
            ));
        }
    }

    Ok(m)
}

/// Describes a message that was written differently than it was read.
fn identical_error(
    sender: &str,
    name: &str,
    test_case: Option<String>,
    m: &impl std::fmt::Debug,
    reparsed: &impl std::fmt::Debug,
    written: &[u8],
    original: &[u8],
    header_length: usize,
) -> String {
    let hex = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let first_difference = original
        .iter()
        .zip(written)
        .position(|(a, b)| a != b)
        .unwrap_or_else(|| original.len().min(written.len()));
    let test_case = test_case.unwrap_or_else(|| wowm_test_named(name, original, header_length));

    format!(
        "{sender} message {name} written differently than read, first difference at byte {first_difference}\nparsed original: {m:#?}\nparsed from written bytes: {reparsed:#?}\noriginal ({} bytes): {}\nwritten  ({} bytes): {}\nwowm test for parsed original:\n{}",
        original.len(),
        hex(original),
        written.len(),
        hex(written),
        test_case,
    )
}

fn describe_failure(
    sender: &str,
    e: &ExpectedOpcodeError,
    frame: &[u8],
    header_length: usize,
) -> String {
    let hex = |bytes: &[u8]| {
        bytes
            .iter()
            .map(|b| format!("{b:02X}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let (header, body) = frame.split_at(header_length);

    format!(
        "{sender} message did not parse: {e:?}\nfull message ({} bytes):\n  header: {}\n  body:   {}\nwowm test:\n{}",
        frame.len(),
        hex(header),
        hex(body),
        wowm_test(e, frame, header_length),
    )
}

/// The fields of the test can not be known since the message did not parse,
/// so they have to be filled in manually.
fn wowm_test(e: &ExpectedOpcodeError, frame: &[u8], header_length: usize) -> String {
    let name = match e {
        ExpectedOpcodeError::Opcode { name, .. } => name.map(|n| n.to_string()),
        // ParseError displays as `'NAME' (opcode, size N) had error ...`
        ExpectedOpcodeError::Parse(p) => p
            .to_string()
            .strip_prefix('\'')
            .and_then(|s| s.split('\'').next())
            .map(|s| s.to_string()),
        ExpectedOpcodeError::Io(_) => None,
    }
    .unwrap_or_else(|| "UNKNOWN".to_string());

    wowm_test_named(&name, frame, header_length)
}

fn wowm_test_named(name: &str, frame: &[u8], header_length: usize) -> String {
    let bytes = |b: &[u8]| {
        b.iter()
            .map(|b| format!("0x{b:02X},"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    // The size is always two bytes, the rest of the header is the opcode
    let (size, rest) = frame.split_at(2);
    let (opcode, body) = rest.split_at(header_length - 2);

    let mut s = format!("test {name} {{\n    /* fields could not be parsed */\n}} [\n");
    s += &format!("    {} /* size */\n", bytes(size));
    s += &format!("    {} /* opcode */\n", bytes(opcode));
    for chunk in body.chunks(16) {
        s += &format!("    {}\n", bytes(chunk));
    }
    s += "] {\n    versions = \"1.12\";\n}";
    s
}
