use serde::Deserialize;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

// To connect a container to a network should use `POST /networks/(id or name)/connect`

#[derive(Deserialize, Debug)]
pub struct Container {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Names")]
    pub names: Vec<String>,
}

#[derive(Deserialize, Debug)]
pub struct Network {
    #[serde(rename = "Id")]
    pub id: String,
    #[serde(rename = "Name")]
    pub name: String,
}

type ContainerList = Vec<Container>;
type NetworkList = Vec<Network>;

fn make_request(content: &[u8], body: Option<&[u8]>) -> std::io::Result<Vec<u8>> {
    let headers = b"\r\n\
          Host: localhost\r\n\
          Connection: close\r\n\
          \r\n";

    let mut content = content.to_vec();
    content.extend_from_slice(headers);

    if let Some(b) = body {
        content.extend_from_slice(b);
    }

    let mut stream = UnixStream::connect("/var/run/docker.sock")?;
    stream.write_all(&content)?;

    let mut buf = Vec::new();
    stream.read_to_end(&mut buf)?;
    Ok(buf)
}

pub fn get_network_id(name: &str) -> std::io::Result<Option<String>> {
    let filter = format!(r#"{{"name":["{}"]}}"#, name);
    let encoded_filter = urlencoding::encode(&filter);
    let raw_str = format!(r#"GET /networks?filters={encoded_filter} HTTP/1.1"#);

    let response = make_request(raw_str.as_bytes(), None)?;
    let body = parse_http_response(&response)?;

    let networks: NetworkList = serde_json::from_slice(&body)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

    Ok(networks
        .iter()
        .find(|n| n.name == name)
        .map(|n| n.id.clone()))
}

pub fn connect_to_network(network_id: &str, container_id: &str) -> std::io::Result<Vec<u8>> {
    let body_str = format!("{{\"Container\": \"{container_id}\"}}");
    let body_rq = body_str.as_bytes();
    let body_len = body_rq.len();

    let raw_str = format!(
        "POST /networks/{network_id}/connect HTTP/1.1\r\nContent-Type: application/json\r\nContent-Length: {body_len}"
    );
    make_request(raw_str.as_bytes(), Some(body_rq))
}

pub fn get_containers() -> std::io::Result<ContainerList> {
    let response = make_request(b"GET /containers/json HTTP/1.1", None)?;

    let body = parse_http_response(&response)?;

    serde_json::from_slice(&body)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

fn parse_http_response(raw: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut headers = [httparse::EMPTY_HEADER; 32];
    let mut response = httparse::Response::new(&mut headers);

    let headers_len = match response.parse(raw) {
        Ok(httparse::Status::Complete(len)) => len,
        Ok(httparse::Status::Partial) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Partial HTTP response",
            ));
        }
        Err(e) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("HTTP parse error: {}", e),
            ));
        }
    };

    // Check for Transfer-Encoding: chunked
    let is_chunked = response.headers.iter().any(|h| {
        h.name.eq_ignore_ascii_case("Transfer-Encoding")
            && std::str::from_utf8(h.value)
                .unwrap_or("")
                .contains("chunked")
    });

    if is_chunked {
        // Decode chunked encoding
        decode_chunked(&raw[headers_len..])
    } else {
        // Use Content-Length
        if let Some(cl_header) = response
            .headers
            .iter()
            .find(|h| h.name.eq_ignore_ascii_case("Content-Length"))
        {
            let cl_str = std::str::from_utf8(cl_header.value).map_err(|_| {
                std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid Content-Length")
            })?;
            let cl: usize = cl_str.parse().map_err(|_| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Content-Length not a number",
                )
            })?;

            Ok(raw[headers_len..headers_len + cl].to_vec())
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "No Content-Length or Transfer-Encoding",
            ))
        }
    }
}

fn decode_chunked(data: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut result = Vec::new();
    let mut pos = 0;

    loop {
        // Find chunk size line (ends with \r\n)
        let line_end = data[pos..]
            .iter()
            .position(|&b| b == b'\r')
            .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid chunk"))?;

        let size_str = std::str::from_utf8(&data[pos..pos + line_end]).map_err(|_| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid chunk size")
        })?;

        // Parse hex chunk size
        let chunk_size = usize::from_str_radix(size_str.trim(), 16).map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("Invalid hex chunk size: {size_str}"),
            )
        })?;

        pos += line_end + 2; // Move past \r\n

        if chunk_size == 0 {
            break; // Last chunk
        }

        // Read chunk data
        result.extend_from_slice(&data[pos..pos + chunk_size]);
        pos += chunk_size + 2; // Skip chunk data + \r\n
    }

    Ok(result)
}
