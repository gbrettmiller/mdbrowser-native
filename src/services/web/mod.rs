//! Fetching over http(s). I/O only: `session::web` decides what to ask for, which
//! redirects to follow, and which responses to take. Pages and images share one
//! fetch loop (`fetch::fetch_bytes`).

mod fetch;

use std::time::{Duration, Instant};

pub use fetch::fetch_bytes;
use fetch::{Refused, fetch_page_bytes};
use url::Url;

use super::files::MAX_BYTES;
use crate::session::error::ErrorCode;
use crate::session::web::{self, Origin};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// For the whole fetch, every redirect included.
const OVERALL_TIMEOUT: Duration = Duration::from_secs(30);

/// How long and how much one fetch may take, redirects included.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub connect: Duration,
    pub overall: Duration,
    pub max_bytes: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { connect: CONNECT_TIMEOUT, overall: OVERALL_TIMEOUT, max_bytes: MAX_BYTES }
    }
}

/// A Markdown page and the URL it was finally found at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    pub url: Url,
    pub source: String,
    /// The address asked for, when this was found in its place (ADR-005).
    pub fallback_from: Option<Url>,
}

/// A Markdown page, with the failure codes pages have always had (phase 2a). When
/// the server answers with something else, Markdown versions of the same page are
/// tried (ADR-005); the result says which address was found.
pub fn fetch(url: &Url, limits: &Limits, origin: Origin) -> Result<Fetched, ErrorCode> {
    fallback(url, limits, origin)
}

fn page(url: &Url, limits: &Limits, origin: Origin) -> Result<Fetched, Refused> {
    let (url, bytes) = fetch_page_bytes(url, limits, origin)?;
    let source = web::to_text(bytes).map_err(Refused::from)?;
    Ok(Fetched { url, source, fallback_from: None })
}

/// `url`, or when it isn't Markdown, the first of its `Link` alternate and `.md`
/// siblings that is. One level only: a candidate's own refusal is never followed,
/// and any other failure (404, timeout, bad body) never starts a search. The whole
/// search shares one deadline, and a candidate off the asked host is fetched as Public.
fn fallback(url: &Url, limits: &Limits, origin: Origin) -> Result<Fetched, ErrorCode> {
    let started = Instant::now();
    let remaining = || Limits { overall: limits.overall.saturating_sub(started.elapsed()), ..*limits };
    let refused = match page(url, limits, origin) {
        Ok(found) => return Ok(found),
        Err(refused) => refused,
    };
    if !matches!(refused.error, web::FetchError::WrongType | web::FetchError::File) {
        return Err(refused.error.for_page());
    }
    let asked = refused.url.as_ref().unwrap_or(url);
    web::candidates(asked, refused.link.as_deref())
        .iter()
        .find_map(|candidate| page(candidate, &remaining(), web::candidate_origin(origin, asked, candidate)).ok())
        .map(|found| Fetched { fallback_from: Some(url.clone()), ..found })
        .ok_or_else(|| {
            if refused.error == web::FetchError::File {
                ErrorCode::IsFile
            } else if has_llms_txt(url, &remaining(), origin) {
                ErrorCode::NotMarkdownWithLlms
            } else {
                ErrorCode::NotMarkdown
            }
        })
}

/// Whether the site answers for `/llms.txt` the way a click on it would be read, so
/// the offer is never made for a page that would only fail. It probes the address the
/// reader asked for, which is the one the offer joins `/llms.txt` onto.
fn has_llms_txt(requested: &Url, limits: &Limits, origin: Origin) -> bool {
    requested.join(web::LLMS_TXT).is_ok_and(|llms| page(&llms, limits, origin).is_ok())
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::net::TcpListener;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    use flate2::Compression;
    use flate2::write::GzEncoder;

    use super::*;
    use crate::services::test_server::{Reply, Server};
    use crate::session::web::{ACCEPT, MAX_REDIRECTS};

    const LIMIT: u64 = 1024;

    fn limits() -> Limits {
        Limits { connect: Duration::from_secs(2), overall: Duration::from_secs(5), max_bytes: LIMIT }
    }

    fn get(url: &str) -> Result<Fetched, ErrorCode> {
        fetch(&Url::parse(url).unwrap(), &limits(), Origin::Trusted)
    }

    fn source(url: &str) -> Result<String, ErrorCode> {
        get(url).map(|fetched| fetched.source)
    }

    fn serve(reply: Reply) -> Server {
        Server::start(move |_| reply.clone())
    }

    fn gzip(bytes: &[u8]) -> Vec<u8> {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
        encoder.write_all(bytes).unwrap();
        encoder.finish().unwrap()
    }

    #[test]
    fn asks_for_markdown_and_returns_the_text_and_its_url() {
        let server = serve(Reply::markdown("# Hi"));
        let fetched = get(&server.url("/a.md")).unwrap();
        assert_eq!(fetched.source, "# Hi");
        assert_eq!(fetched.url.as_str(), server.url("/a.md"));
        let headers = &server.requests()[0].headers;
        assert_eq!(headers["accept"], ACCEPT);
        assert!(headers["user-agent"].starts_with("mdbrowser/"), "{headers:?}");
    }

    #[test]
    fn follows_redirects_and_reports_where_it_ended() {
        let server = Server::start(|request| match request.path.as_str() {
            "/old.md" => Reply::redirect(301, "/new.md"),
            _ => Reply::markdown("new"),
        });
        let fetched = get(&server.url("/old.md")).unwrap();
        assert_eq!((fetched.source.as_str(), fetched.url.as_str()), ("new", server.url("/new.md").as_str()));
    }

    #[test]
    fn a_redirect_loop_stops_one_request_past_the_limit() {
        let server = serve(Reply::redirect(302, "/loop.md"));
        assert_eq!(source(&server.url("/loop.md")), Err(ErrorCode::BadRedirect));
        assert_eq!(server.requests().len() as u32, MAX_REDIRECTS + 1);
    }

    #[test]
    fn the_overall_limit_covers_every_hop() {
        let server = Server::start(|request| {
            std::thread::sleep(Duration::from_millis(150));
            Reply::redirect(302, &format!("{}x", request.path))
        });
        let quick = Limits { overall: Duration::from_millis(400), ..limits() };
        let started = Instant::now();
        let result = fetch(&Url::parse(&server.url("/a.md")).unwrap(), &quick, Origin::Trusted).map(|f| f.source);
        assert_eq!(result, Err(ErrorCode::TimedOut));
        assert!(server.requests().len() < 4, "stopped by the deadline, not the hop limit");
        assert!(started.elapsed() < Duration::from_secs(3), "{:?}", started.elapsed());
    }

    #[test]
    fn redirects_without_a_readable_location_are_refused() {
        assert_eq!(source(&serve(Reply::new(302)).url("/a.md")), Err(ErrorCode::BadRedirect));
        let garbled = serve(Reply::new(302).raw_header("Location", b"/\xff\xfe.md"));
        assert_eq!(source(&garbled.url("/a.md")), Err(ErrorCode::BadRedirect));
    }

    #[test]
    fn failing_statuses() {
        for (status, code) in [
            (404, ErrorCode::NotFound),
            (410, ErrorCode::NotFound),
            (403, ErrorCode::NeedsSignIn(403)),
            (400, ErrorCode::Refused(400)),
            (429, ErrorCode::Busy(429)),
            (500, ErrorCode::ServerError(500)),
        ] {
            assert_eq!(source(&serve(Reply::new(status)).url("/a.md")), Err(code), "{status}");
        }
    }

    #[test]
    fn bodies_over_the_limit_are_unreadable() {
        let at_limit = "x".repeat(LIMIT as usize);
        assert_eq!(source(&serve(Reply::markdown(&at_limit)).url("/a.md")), Ok(at_limit.clone()));
        let over = at_limit + "x";
        assert_eq!(source(&serve(Reply::markdown(&over)).url("/a.md")), Err(ErrorCode::Unreadable));
    }

    #[test]
    fn the_limit_applies_after_decompression() {
        let small = Reply::markdown("").header("Content-Encoding", "gzip").body(gzip(b"# zipped"));
        assert_eq!(source(&serve(small).url("/a.md")), Ok("# zipped".into()));
        let bomb = Reply::markdown("").header("Content-Encoding", "gzip").body(gzip(&vec![b'x'; 64 * 1024]));
        assert_eq!(source(&serve(bomb).url("/a.md")), Err(ErrorCode::Unreadable));
        let corrupt = Reply::markdown("").header("Content-Encoding", "gzip").body("not gzip at all");
        assert_eq!(source(&serve(corrupt).url("/a.md")), Err(ErrorCode::Unreadable));
    }

    #[test]
    fn only_strict_utf8_is_readable() {
        let invalid = Reply::markdown("").body(b"caf\xe9".to_vec());
        assert_eq!(source(&serve(invalid).url("/a.md")), Err(ErrorCode::Unreadable));
    }

    #[test]
    fn a_declared_charset_other_than_utf8_is_unreadable() {
        let latin1 =
            Reply::new(200).header("Content-Type", "text/markdown; charset=iso-8859-1").body(b"caf\xe9".to_vec());
        assert_eq!(source(&serve(latin1).url("/a.md")), Err(ErrorCode::Unreadable));
    }

    #[test]
    fn a_leading_byte_order_mark_is_dropped() {
        assert_eq!(source(&serve(Reply::markdown("\u{feff}# Hi")).url("/a.md")), Ok("# Hi".into()));
    }

    #[test]
    fn the_response_type_and_path_decide_what_is_markdown() {
        let html = Reply::new(200).header("Content-Type", "text/html").body("<p>hi</p>");
        assert_eq!(source(&serve(html).url("/a.md")), Err(ErrorCode::NotMarkdown));
        let untyped =
            Server::start(
                |request| if request.path == "/a.md" { Reply::new(200).body("# Hi") } else { Reply::new(404) },
            );
        assert_eq!(source(&untyped.url("/a.md")), Ok("# Hi".into()));
        let only_a =
            Server::start(|request| if request.path == "/a" { Reply::new(200).body("# Hi") } else { Reply::new(404) });
        assert_eq!(source(&only_a.url("/a")), Err(ErrorCode::NotMarkdown));
        assert_eq!(source(&serve(Reply::new(204)).url("/empty.md")), Ok(String::new()));
    }

    fn html() -> Reply {
        Reply::new(200).header("Content-Type", "text/html").body("<p>hi</p>")
    }

    /// `/post` is HTML; `/post.md` is Markdown.
    fn site(page: Reply) -> Server {
        Server::start(move |request| match request.path.as_str() {
            "/post.md" => Reply::markdown("# Found"),
            "/raw/post.md" => Reply::markdown("# Alternate"),
            "/post" => page.clone(),
            _ => Reply::new(404),
        })
    }

    fn fall(server: &Server, path: &str) -> Result<Fetched, ErrorCode> {
        fallback(&Url::parse(&server.url(path)).unwrap(), &limits(), Origin::Trusted)
    }

    fn paths(server: &Server) -> Vec<String> {
        server.requests().into_iter().map(|request| request.path).collect()
    }

    #[test]
    fn an_html_page_falls_back_to_its_md_sibling() {
        let server = site(html());
        let found = fall(&server, "/post").unwrap();
        assert_eq!((found.url.path(), found.source.as_str()), ("/post.md", "# Found"));
        assert_eq!(found.fallback_from, Some(Url::parse(&server.url("/post")).unwrap()));
    }

    #[test]
    fn a_trailing_slash_tries_the_sibling_then_the_index() {
        let server = Server::start(|request| match request.path.as_str() {
            "/post/" => html(),
            "/post/index.md" => Reply::markdown("# Index"),
            _ => Reply::new(404),
        });
        let found = fall(&server, "/post/").unwrap();
        assert_eq!(found.url.path(), "/post/index.md");
        assert_eq!(found.fallback_from, Some(Url::parse(&server.url("/post/")).unwrap()));
        assert_eq!(paths(&server), ["/post/", "/post.md", "/post/index.md"]);
    }

    #[test]
    fn a_redirected_page_looks_for_siblings_of_where_it_ended() {
        let server = Server::start(|request| match request.path.as_str() {
            "/old" => Reply::redirect(302, "/new"),
            "/new" => html(),
            "/new.md" => Reply::markdown("# New"),
            _ => Reply::new(404),
        });
        let found = fall(&server, "/old").unwrap();
        assert_eq!(found.url.path(), "/new.md");
        assert_eq!(found.fallback_from, Some(Url::parse(&server.url("/old")).unwrap()));
        assert!(!paths(&server).contains(&"/old.md".to_string()));
    }

    #[test]
    fn a_failing_alternate_falls_through_to_the_sibling() {
        for alternate in
            [Reply::new(500), Reply::new(200).header("Content-Type", "text/markdown").body("x".repeat(2000))]
        {
            let linked = html().header("Link", r#"</raw/post.md>; rel="alternate"; type="text/markdown""#);
            let server = Server::start(move |request| match request.path.as_str() {
                "/post" => linked.clone(),
                "/raw/post.md" => alternate.clone(),
                "/post.md" => Reply::markdown("# Found"),
                _ => Reply::new(404),
            });
            assert_eq!(fall(&server, "/post").unwrap().url.path(), "/post.md");
        }
    }

    #[test]
    fn a_link_alternate_wins_over_the_sibling() {
        let linked = html().header("Link", r#"</raw/post.md>; rel="alternate"; type="text/markdown""#);
        let found = fallback(&Url::parse(&site(linked).url("/post")).unwrap(), &limits(), Origin::Trusted).unwrap();
        assert_eq!((found.url.path(), found.source.as_str()), ("/raw/post.md", "# Alternate"));
    }

    #[test]
    fn a_link_to_another_host_is_never_followed() {
        let elsewhere = html().header("Link", r#"<https://evil.example/p.md>; rel="alternate"; type="text/markdown""#);
        let found = fallback(&Url::parse(&site(elsewhere).url("/post")).unwrap(), &limits(), Origin::Trusted).unwrap();
        assert_eq!(found.url.path(), "/post.md");
    }

    #[test]
    fn nothing_found_keeps_the_original_error() {
        let server = Server::start(|request| if request.path == "/post" { html() } else { Reply::new(404) });
        let result = fallback(&Url::parse(&server.url("/post")).unwrap(), &limits(), Origin::Trusted);
        assert_eq!(result, Err(ErrorCode::NotMarkdown));
    }

    #[test]
    fn a_file_says_so_still_tries_fallbacks_and_offers_no_llms_txt() {
        let server = Server::start(|request| match request.path.as_str() {
            "/archive" => Reply::new(200).header("Content-Type", "application/zip").body("PK"),
            "/download" => Reply::new(200).header("Content-Type", "application/zip").body("PK"),
            "/download.md" => Reply::markdown("# Download notes"),
            "/llms.txt" => Reply::markdown("# Site"),
            _ => Reply::new(404),
        });
        let result = fallback(&Url::parse(&server.url("/archive")).unwrap(), &limits(), Origin::Trusted);
        assert_eq!(result, Err(ErrorCode::IsFile));
        let found = fallback(&Url::parse(&server.url("/download")).unwrap(), &limits(), Origin::Trusted).unwrap();
        assert_eq!(found.source, "# Download notes");
    }

    fn with_llms(llms: Reply) -> Server {
        Server::start(move |request| match request.path.as_str() {
            "/post" => html(),
            "/llms.txt" => llms.clone(),
            _ => Reply::new(404),
        })
    }

    #[test]
    fn a_site_with_an_llms_txt_says_so() {
        let plain = Reply::new(200).header("Content-Type", "text/plain; charset=utf-8").body("# Site");
        for llms in [Reply::markdown("# Site"), plain] {
            let result = fallback(&Url::parse(&with_llms(llms).url("/post")).unwrap(), &limits(), Origin::Trusted);
            assert_eq!(result, Err(ErrorCode::NotMarkdownWithLlms));
        }
    }

    #[test]
    fn a_missing_or_unreadable_llms_txt_is_not_offered() {
        for llms in [Reply::new(404), Reply::new(500), html()] {
            let result = fallback(&Url::parse(&with_llms(llms).url("/post")).unwrap(), &limits(), Origin::Trusted);
            assert_eq!(result, Err(ErrorCode::NotMarkdown));
        }
    }

    #[test]
    fn an_llms_txt_that_cannot_be_read_is_not_offered() {
        let looping = Server::start(|request| match request.path.as_str() {
            "/post" => html(),
            "/llms.txt" => Reply::redirect(302, "/llms.txt"),
            _ => Reply::new(404),
        });
        let latin = Reply::new(200).header("Content-Type", "text/markdown; charset=iso-8859-1").body("# Site");
        let replies = [
            Reply::markdown(&"x".repeat(2000)),
            Reply::new(200).header("Content-Type", "text/markdown").body(vec![0xff, 0xfe]),
            latin,
        ];
        for llms in replies {
            assert_eq!(fall(&with_llms(llms), "/post"), Err(ErrorCode::NotMarkdown));
        }
        assert_eq!(fall(&looping, "/post"), Err(ErrorCode::NotMarkdown));
    }

    #[test]
    fn the_search_shares_one_deadline() {
        let server = Server::start(|request| match request.path.as_str() {
            "/post" => html(),
            _ => {
                std::thread::sleep(Duration::from_millis(300));
                Reply::new(404)
            }
        });
        let quick = Limits { overall: Duration::from_millis(500), ..limits() };
        let started = Instant::now();
        let result = fallback(&Url::parse(&server.url("/post")).unwrap(), &quick, Origin::Trusted);
        assert_eq!(result, Err(ErrorCode::NotMarkdown));
        assert!(started.elapsed() < Duration::from_millis(1500), "{:?}", started.elapsed());
    }

    #[test]
    fn llms_txt_is_only_looked_for_when_nothing_else_was_found() {
        let server = site(html());
        fallback(&Url::parse(&server.url("/post")).unwrap(), &limits(), Origin::Trusted).unwrap();
        assert!(server.requests().iter().all(|request| request.path != "/llms.txt"));
    }

    #[test]
    fn a_fallback_that_is_html_too_does_not_chain() {
        let server = Server::start(|request| match request.path.as_str() {
            "/post" => html(),
            "/post.md" => html().header("Link", r#"</x.md>; rel="alternate"; type="text/markdown""#),
            "/x.md" => Reply::markdown("# Chained"),
            _ => Reply::new(404),
        });
        let result = fallback(&Url::parse(&server.url("/post")).unwrap(), &limits(), Origin::Trusted);
        assert_eq!(result, Err(ErrorCode::NotMarkdown));
        assert!(server.requests().iter().all(|request| request.path != "/x.md"));
    }

    #[test]
    fn only_a_wrong_type_starts_a_fallback() {
        for status in [404, 500] {
            let server = Server::start(move |request| match request.path.as_str() {
                "/post.md" => Reply::markdown("# Found"),
                _ => Reply::new(status),
            });
            let expected = if status == 404 { ErrorCode::NotFound } else { ErrorCode::ServerError(500) };
            assert_eq!(fall(&server, "/post"), Err(expected), "{status}");
            assert_eq!(paths(&server), ["/post"], "{status}");
        }
    }

    #[test]
    fn markdown_is_returned_as_it_is() {
        let server = Server::start(|_| Reply::markdown("# Here"));
        let found = fall(&server, "/post").unwrap();
        assert_eq!((found.url.path(), found.source.as_str()), ("/post", "# Here"));
        assert_eq!(found.fallback_from, None);
        assert_eq!(server.requests().len(), 1);
    }

    #[test]
    fn a_silent_server_times_out() {
        let silent = TcpListener::bind("127.0.0.1:0").unwrap(); // connects, never answers
        let url = Url::parse(&format!("http://{}/a.md", silent.local_addr().unwrap())).unwrap();
        let quick = Limits { overall: Duration::from_millis(300), ..limits() };
        let started = Instant::now();
        assert_eq!(fetch(&url, &quick, Origin::Trusted).map(|f| f.source), Err(ErrorCode::TimedOut));
        let waited = started.elapsed();
        assert!(waited >= Duration::from_millis(250) && waited < Duration::from_secs(3), "{waited:?}");
    }

    #[test]
    fn a_body_that_stalls_past_the_deadline_times_out() {
        let stalled = serve(Reply::markdown("# Hi").cut_short(100, Duration::from_secs(5)));
        let quick = Limits { overall: Duration::from_millis(300), ..limits() };
        let started = Instant::now();
        let result = fetch(&Url::parse(&stalled.url("/a.md")).unwrap(), &quick, Origin::Trusted).map(|f| f.source);
        assert_eq!(result, Err(ErrorCode::TimedOut));
        assert!(started.elapsed() < Duration::from_secs(3), "{:?}", started.elapsed());
    }

    #[test]
    fn a_body_cut_off_by_the_server_is_unreadable() {
        let cut = serve(Reply::markdown("# Hi").cut_short(100, Duration::ZERO));
        assert_eq!(source(&cut.url("/a.md")), Err(ErrorCode::Unreadable));
    }

    #[test]
    fn encodings_ureq_does_not_decode_are_unreadable() {
        for encoding in ["br", "deflate", "x-gzip", "GZIP"] {
            let encoded = Reply::markdown("# Hi").header("Content-Encoding", encoding);
            assert_eq!(source(&serve(encoded).url("/a.md")), Err(ErrorCode::Unreadable), "{encoding}");
        }
        let identity = Reply::markdown("# Hi").header("Content-Encoding", "identity");
        assert_eq!(source(&serve(identity).url("/a.md")), Ok("# Hi".into()));
    }

    #[test]
    fn a_refused_connection_is_unreachable() {
        // Dropped at once. A parallel test could in theory be given the same port
        // in between; the window is a few microseconds. Windows retries a refused
        // connection for about two seconds before reporting it, so this uses the
        // app's own limits rather than the tests' short connect timeout.
        let addr = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let url = Url::parse(&format!("http://{addr}/a.md")).unwrap();
        let result = fetch(&url, &Limits::default(), Origin::Trusted).map(|f| f.source);
        assert_eq!(result, Err(ErrorCode::Unreachable));
    }

    #[test]
    /// ureq's `cookies` feature is off; this guards against it being turned on.
    fn cookies_are_never_sent_back() {
        let server = Server::start(|request| match request.path.as_str() {
            "/a.md" => Reply::redirect(302, "/b.md").header("Set-Cookie", "session=1; Path=/"),
            _ => Reply::markdown("b"),
        });
        assert_eq!(source(&server.url("/a.md")), Ok("b".into()));
        assert!(server.requests().iter().all(|request| !request.headers.contains_key("cookie")));
    }

    #[test]
    fn typed_credentials_never_follow_a_redirect() {
        let target = serve(Reply::markdown("b"));
        let target_url = target.url("/b.md");
        let origin = Server::start(move |_| Reply::redirect(302, &target_url));
        let typed = origin.url("/a.md").replace("http://", "http://user:pw@");
        assert_eq!(source(&typed), Ok("b".into()));
        assert!(origin.requests()[0].headers.contains_key("authorization"), "the typed host gets them");
        assert!(!target.requests()[0].headers.contains_key("authorization"));
    }

    /// The About page says the app makes no request the reader did not cause, and has no
    /// analytics or update check (ADR-013). This keeps that true: HTTP is only used here.
    #[test]
    fn only_the_web_service_uses_the_http_client() {
        fn rust_files(dir: &Path) -> Vec<PathBuf> {
            std::fs::read_dir(dir)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .flat_map(|path| if path.is_dir() { rust_files(&path) } else { vec![path] })
                .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
                .collect()
        }
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let web = src.join("services").join("web");
        let strays: Vec<_> = rust_files(&src)
            .into_iter()
            .filter(|path| !path.starts_with(&web))
            .filter(|path| {
                let text = std::fs::read_to_string(path).unwrap();
                ["ureq::", "use ureq", "TcpStream"].iter().any(|used| text.contains(used))
            })
            .collect();
        assert!(strays.is_empty(), "the HTTP client is used outside services/web: {strays:?}");
    }
}
