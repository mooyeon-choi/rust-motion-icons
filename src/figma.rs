use std::{collections::HashMap, env, time::Duration};

use reqwest::{Client, Response, StatusCode, Url, header::HeaderValue, redirect};
use serde::Deserialize;

const MAX_METADATA_BYTES: usize = 64 * 1024;
const MAX_SVG_BYTES: usize = 1024 * 1024;

struct Selection {
    file_key: String,
    node_id: String,
    version: Option<String>,
}

impl Selection {
    fn parse(link: &str) -> Result<Self, String> {
        let invalid = "Use an HTTPS Figma design or file link copied from a selected layer.";
        let url = Url::parse(link.trim()).map_err(|_| invalid)?;
        if !https_without_credentials(&url)
            || !matches!(url.host_str(), Some("figma.com" | "www.figma.com"))
        {
            return Err(invalid.into());
        }
        let parts: Vec<_> = url.path().trim_end_matches('/').split('/').collect();
        let file_key = match parts.as_slice() {
            ["", "design" | "file", main, "branch", branch, ..] if valid_key(main) => *branch,
            ["", "design" | "file", key] | ["", "design" | "file", key, _] => *key,
            _ => return Err(invalid.into()),
        };
        if !valid_key(file_key) {
            return Err(invalid.into());
        }

        let mut node_id = None;
        let mut version = None;
        for (key, value) in url.query_pairs() {
            match key.as_ref() {
                "node-id" => {
                    let normalized = value.replace('-', ":");
                    if node_id.is_some() || !valid_node_id(&normalized) {
                        return Err("The Figma link must contain one valid node-id.".into());
                    }
                    node_id = Some(normalized);
                }
                "version-id" => {
                    if version.is_some() || !digits(&value) {
                        return Err("The Figma version-id must be a single numeric ID.".into());
                    }
                    version = Some(value.into_owned());
                }
                _ => {}
            }
        }
        Ok(Self {
            file_key: file_key.to_owned(),
            node_id: node_id
                .ok_or("Select a layer in Figma and copy its link including node-id.")?,
            version,
        })
    }
}

fn https_without_credentials(url: &Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
}

fn valid_key(key: &str) -> bool {
    !key.is_empty() && key.len() <= 128 && key.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn digits(part: &str) -> bool {
    !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())
}

fn valid_node_id(id: &str) -> bool {
    id.len() <= 512
        && id.strip_prefix('I').unwrap_or(id).split(';').all(|part| {
            part.split_once(':')
                .is_some_and(|(a, b)| digits(a) && digits(b))
        })
}

fn asset_url(raw: &str) -> Result<Url, String> {
    let invalid = "Figma returned an unsupported SVG download address.";
    let url = Url::parse(raw).map_err(|_| invalid)?;
    let trusted = match url.host_str() {
        Some(
            "s3-alpha-sig.figma.com"
            | "s3-alpha.figma.com"
            | "figma-alpha-api.s3.us-west-2.amazonaws.com"
            | "figma-alpha-api.s3-us-west-2.amazonaws.com"
            | "figma-alpha-api.s3.amazonaws.com",
        ) => true,
        Some("s3.us-west-2.amazonaws.com" | "s3-us-west-2.amazonaws.com" | "s3.amazonaws.com") => {
            url.path().starts_with("/figma-alpha-api/")
        }
        _ => false,
    };
    if !https_without_credentials(&url) || !trusted {
        return Err(invalid.into());
    }
    Ok(url)
}

async fn limited_body(mut response: Response, limit: usize) -> Result<Vec<u8>, String> {
    if response
        .content_length()
        .is_some_and(|length| length > limit as u64)
    {
        return Err(format!("Figma response exceeds the {limit}-byte limit."));
    }
    let mut body = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "Could not read the Figma response.")?
    {
        if chunk.len() > limit - body.len() {
            return Err(format!("Figma response exceeds the {limit}-byte limit."));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

#[derive(Deserialize)]
struct Export {
    images: HashMap<String, Option<String>>,
}

async fn export_url(
    client: &Client,
    endpoint: Url,
    selection: &Selection,
    token: &str,
) -> Result<Url, String> {
    let mut credential = HeaderValue::from_str(token)
        .map_err(|_| "FIGMA_ACCESS_TOKEN contains invalid characters.")?;
    credential.set_sensitive(true);
    let mut request = client
        .get(endpoint)
        .header("X-Figma-Token", credential)
        .query(&[
            ("ids", selection.node_id.as_str()),
            ("format", "svg"),
            ("svg_outline_text", "true"),
            ("use_absolute_bounds", "true"),
        ]);
    if let Some(version) = &selection.version {
        request = request.query(&[("version", version)]);
    }
    let response = request
        .send()
        .await
        .map_err(|_| "Could not reach the Figma export API.")?;
    match response.status() {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN =>
            return Err("Figma denied access. Check FIGMA_ACCESS_TOKEN, file_content:read scope, and permission to view this file.".into()),
        StatusCode::NOT_FOUND => return Err("Figma could not find the file or selected node.".into()),
        StatusCode::TOO_MANY_REQUESTS => {
            let retry_after = response.headers().get("retry-after").and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<u64>().ok());
            return Err(match retry_after {
                Some(seconds) => format!("Figma rate limit reached. Retry in {seconds} seconds."),
                None => "Figma rate limit reached. Try again later.".into(),
            });
        }
        code if !code.is_success() => return Err(format!("Figma export failed (HTTP {}).", code.as_u16())),
        _ => {}
    }
    let result: Export = serde_json::from_slice(&limited_body(response, MAX_METADATA_BYTES).await?)
        .map_err(|_| "Figma returned invalid export metadata.")?;
    let raw_url = result
        .images
        .get(&selection.node_id)
        .and_then(Option::as_deref)
        .ok_or(
            "Figma could not render this node. Select a visible icon layer and copy its link.",
        )?;
    asset_url(raw_url)
}

async fn download_svg(client: &Client, url: Url) -> Result<String, String> {
    // Signed asset URLs are fetched without the Figma API credential.
    let response = client
        .get(url)
        .send()
        .await
        .map_err(|_| "Could not download the exported Figma SVG.")?;
    if !response.status().is_success() {
        return Err(format!(
            "Figma SVG download failed (HTTP {}).",
            response.status().as_u16()
        ));
    }
    let bytes = limited_body(response, MAX_SVG_BYTES).await?;
    String::from_utf8(bytes).map_err(|_| "Figma returned an SVG that is not UTF-8 text.".into())
}

fn http_client(builder: reqwest::ClientBuilder) -> Result<Client, String> {
    builder
        .timeout(Duration::from_secs(20))
        .redirect(redirect::Policy::none())
        .build()
        .map_err(|_| "Could not initialize the Figma HTTPS client.".into())
}

pub(crate) async fn fetch_svg(link: &str) -> Result<String, String> {
    let selection = Selection::parse(link)?;
    let token = env::var("FIGMA_ACCESS_TOKEN")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .ok_or(
            "Set FIGMA_ACCESS_TOKEN in the server environment with Figma file_content:read access.",
        )?;
    let client = http_client(Client::builder())?;
    let endpoint = Url::parse(&format!(
        "https://api.figma.com/v1/images/{}",
        selection.file_key
    ))
    .map_err(|_| "Invalid Figma file key.")?;
    let url = export_url(&client, endpoint, &selection, &token).await?;
    download_svg(&client, url).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        thread,
    };

    #[test]
    fn design_and_branch_links_resolve_the_selected_node() {
        let regular =
            Selection::parse("https://www.figma.com/design/RealKey123/Icons?node-id=12-34&t=share")
                .unwrap();
        assert_eq!(
            (regular.file_key.as_str(), regular.node_id.as_str()),
            ("RealKey123", "12:34")
        );
        let branch = Selection::parse("https://figma.com/file/Main123/branch/Branch456/Icons?version-id=987&node-id=I12%3A34%3B5%3A6").unwrap();
        assert_eq!(
            (
                branch.file_key.as_str(),
                branch.node_id.as_str(),
                branch.version.as_deref()
            ),
            ("Branch456", "I12:34;5:6", Some("987"))
        );
        for link in [
            "https://www.figma.com/design/Key/Icons",
            "http://www.figma.com/file/Key/?node-id=1-2",
            "https://www.figma.com.other.example/design/Key/Icons?node-id=1-2",
            "https://figma.com/design/Key/?node-id=1-2,3-4",
            "https://figma.com/design/Key/?node-id=1-2&node-id=3-4",
            "https://figma.com/design/Key/?node-id=a-b",
            "https://user@figma.com/design/Key/?node-id=1-2",
        ] {
            assert!(Selection::parse(link).is_err());
        }
    }

    #[test]
    fn only_expected_https_asset_hosts_are_accepted() {
        assert!(asset_url("https://s3-us-west-2.amazonaws.com/figma-alpha-api/img/path").is_ok());
        for url in [
            "http://s3-alpha-sig.figma.com/path",
            "https://127.0.0.1/file.svg",
            "https://s3-alpha-sig.figma.com.example.org/s.svg",
            "https://s3.us-west-2.amazonaws.com/other-bucket/data.svg",
            "https://figma-alpha-api.s3.amazonaws.com:1234/svg",
        ] {
            assert!(asset_url(url).is_err());
        }
    }

    fn fixture(status: &str, headers: &str, body: &str) -> (Url, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = Url::parse(&format!("http://{}/", listener.local_addr().unwrap())).unwrap();
        let response = format!("HTTP/1.1 {status}\r\n{headers}Connection: close\r\n\r\n{body}");
        let handle = thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(4)))
                .unwrap();
            let mut received = String::new();
            for line in BufReader::new(&socket).lines() {
                let line = line.unwrap();
                if line.is_empty() {
                    break;
                }
                received.push_str(&line);
                received.push('\n');
            }
            let _ = socket.write_all(response.as_bytes());
            received
        });
        (url, handle)
    }

    #[tokio::test]
    async fn metadata_authentication_and_asset_download_are_separate_requests() {
        let client = http_client(Client::builder().no_proxy()).unwrap();
        let selection =
            Selection::parse("https://www.figma.com/design/Key/Icon?node-id=5-6&version-id=42")
                .unwrap();
        let (api, api_request) = fixture(
            "200 OK",
            "",
            r#"{"images":{"5:6":"https://s3-alpha-sig.figma.com/example.svg?signature=fixture"}}"#,
        );
        let export = export_url(
            &client,
            api.join("v1/images/Key").unwrap(),
            &selection,
            "test-token",
        )
        .await
        .unwrap();
        assert_eq!(export.host_str(), Some("s3-alpha-sig.figma.com"));
        let sent = api_request.join().unwrap();
        let target = api.join(sent.split_whitespace().nth(1).unwrap()).unwrap();
        assert_eq!(target.path(), "/v1/images/Key");
        let query: HashMap<_, _> = target.query_pairs().collect();
        for (key, value) in [
            ("ids", "5:6"),
            ("format", "svg"),
            ("svg_outline_text", "true"),
            ("use_absolute_bounds", "true"),
            ("version", "42"),
        ] {
            assert_eq!(query[key], value);
        }
        assert!(
            sent.to_ascii_lowercase()
                .contains("x-figma-token: test-token")
        );
        let (asset, asset_request) = fixture("200 OK", "", "<svg/>");
        assert_eq!(download_svg(&client, asset).await.unwrap(), "<svg/>");
        assert!(
            !asset_request
                .join()
                .unwrap()
                .to_ascii_lowercase()
                .contains("x-figma-token")
        );
    }

    #[tokio::test]
    async fn body_limit_applies_with_and_without_a_declared_length() {
        let client = http_client(Client::builder().no_proxy()).unwrap();
        for headers in ["Content-Length: 5\r\n", ""] {
            let (asset, request) = fixture("200 OK", headers, "12345");
            let response = client.get(asset).send().await.unwrap();
            let error = limited_body(response, 4).await.unwrap_err();
            request.join().unwrap();
            assert!(error.contains("4-byte limit"));
        }
    }

    #[tokio::test]
    async fn unrenderable_and_failed_exports_return_actionable_redacted_errors() {
        let client = http_client(Client::builder().no_proxy()).unwrap();
        let selection =
            Selection::parse("https://www.figma.com/file/Key/Icon?node-id=5-6").unwrap();
        for (code, headers, body, expected) in [
            (
                "200 OK",
                "",
                r#"{"images":{"5:6":null}}"#,
                "could not render",
            ),
            (
                "200 OK",
                "",
                r#"{"images":{"5:6":"https://untrusted.invalid/p?signature=secret"}}"#,
                "unsupported",
            ),
            (
                "302 Found",
                "Location: https://untrusted.invalid/secret\r\n",
                "",
                "HTTP 302",
            ),
            ("200 OK", "", "secret", "invalid export metadata"),
            ("403 Forbidden", "", "secret", "denied"),
            ("404 Not Found", "", "secret", "find"),
            (
                "429 Too Many Requests",
                "Retry-After: 12\r\n",
                "secret",
                "12 seconds",
            ),
        ] {
            let (api, request) = fixture(code, headers, body);
            let error = export_url(&client, api, &selection, "secret")
                .await
                .unwrap_err();
            request.join().unwrap();
            assert!(error.contains(expected), "{error}");
            assert!(!error.contains("secret"));
        }
    }
}
