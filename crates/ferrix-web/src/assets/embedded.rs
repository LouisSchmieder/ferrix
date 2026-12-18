use axum::Router;
use axum::extract::Path;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;

pub(crate) struct Asset {
    /// Contains a hash of the content, so that browsers never have to ask for it again.
    pub(crate) name: &'static str,
    pub(crate) content_type: &'static str,
    pub(crate) content: &'static [u8],
    pub(crate) gzip: &'static [u8],
    pub(crate) brotli: &'static [u8],
}

pub(crate) fn router(assets: &'static [Asset]) -> Router {
    let serve = async move |Path(name): Path<String>, headers: HeaderMap| {
        assets.iter().find(|asset| asset.name == name).map_or_else(
            || StatusCode::NOT_FOUND.into_response(),
            |asset| respond(asset, &headers),
        )
    };
    Router::new().route("/{name}", get(serve))
}

fn respond(asset: &Asset, request: &HeaderMap) -> Response {
    let headers = [
        (header::CONTENT_TYPE, asset.content_type),
        (header::CACHE_CONTROL, "public, max-age=31536000, immutable"),
        (header::VARY, "accept-encoding"),
    ];
    if accepts(request, "br") {
        (headers, [(header::CONTENT_ENCODING, "br")], asset.brotli).into_response()
    } else if accepts(request, "gzip") {
        (headers, [(header::CONTENT_ENCODING, "gzip")], asset.gzip).into_response()
    } else {
        (headers, asset.content).into_response()
    }
}

/// Whether the client names the encoding in `Accept-Encoding`, without the weight 0, which
/// excludes it.
fn accepts(request: &HeaderMap, encoding: &str) -> bool {
    request
        .get_all(header::ACCEPT_ENCODING)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .any(|entry| {
            let (name, weight) = entry.split_once(';').unwrap_or((entry, ""));
            let excluded = weight
                .split_once('=')
                .is_some_and(|(_, weight)| weight.trim().parse() == Ok(0.0_f32));
            name.trim().eq_ignore_ascii_case(encoding) && !excluded
        })
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    use super::*;

    static ASSETS: &[Asset] = &[
        Asset {
            name: "ferrix.1a.css",
            content_type: "text/css",
            content: b"css",
            gzip: b"css as gzip",
            brotli: b"css as brotli",
        },
        Asset {
            name: "ferrix.1a.wasm",
            content_type: "application/wasm",
            content: b"wasm",
            gzip: b"wasm as gzip",
            brotli: b"wasm as brotli",
        },
    ];

    async fn request(path: &str, accept_encoding: &[&str]) -> Response {
        let mut request = Request::get(path);
        for value in accept_encoding {
            request = request.header("accept-encoding", *value);
        }
        router(ASSETS)
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn the_best_encoding_that_the_client_accepts_is_served() {
        for (accept_encoding, encoding, body) in [
            (
                &["gzip, deflate, br, zstd"][..],
                Some("br"),
                "wasm as brotli",
            ),
            (&["gzip", "br"], Some("br"), "wasm as brotli"),
            (&["BR;q=0.1, gzip"], Some("br"), "wasm as brotli"),
            (&["gzip, deflate"], Some("gzip"), "wasm as gzip"),
            (&["br;q=0, gzip;q=1.0"], Some("gzip"), "wasm as gzip"),
            (&["br; q=0.000, gzip ; q=0"], None, "wasm"),
            (&["zstd"], None, "wasm"),
            (&[], None, "wasm"),
        ] {
            let response = request("/ferrix.1a.wasm", accept_encoding).await;

            let headers = response.headers();
            let sent = headers
                .get("content-encoding")
                .map(|it| it.to_str().unwrap());
            assert_eq!(sent, encoding, "{accept_encoding:?}");
            assert_eq!(headers["vary"], "accept-encoding");
            assert_eq!(headers["content-type"], "application/wasm");
            let sent = to_bytes(response.into_body(), 100).await.unwrap();
            assert_eq!(sent, body, "{accept_encoding:?}");
        }
    }

    #[tokio::test]
    async fn browsers_may_keep_assets_for_a_year() {
        let response = request("/ferrix.1a.css", &[]).await;

        assert_eq!(response.headers()["content-type"], "text/css");
        assert_eq!(
            response.headers()["cache-control"],
            "public, max-age=31536000, immutable"
        );
    }

    #[tokio::test]
    async fn an_asset_of_another_version_is_not_found() {
        let response = request("/ferrix.2b.css", &["br"]).await;

        assert_eq!(response.status(), 404);
        assert!(!response.headers().contains_key("cache-control"));
    }
}
