//! What a link clicked inside a document does: the UI asks, the core decides
//! (spec 07, "Links").

use percent_encoding::percent_decode_str;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use crate::Result;
use crate::paths::{href_scheme, resolve_href};
use crate::workspace::Workspace;

/// Longest web or e-mail address that leaves the app, in bytes.
pub const MAX_EXTERNAL_URL_BYTES: usize = 4096;

/// Where a clicked link leads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "kind")]
#[ts(export)]
pub enum LinkTarget {
    /// Web or e-mail: opens in the system's browser or mail app.
    External { url: String },
    /// Another document of the workspace: opens in Folio.
    Document { id: Uuid },
    /// A file Folio does not open, or a path outside the workspace.
    Unsupported,
    /// A point in the same document.
    Anchor { fragment: String },
    /// Any other scheme (`file:`, `javascript:`...): nothing happens.
    Ignored,
}

/// The words of the external link confirmation, in the active language: the
/// UI sends them, and the backend adds the host and the address it resolved
/// itself (spec 07, "Diálogo Abrir link externo?").
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
#[ts(export)]
pub struct ExternalLinkPrompt {
    pub title: String,
    pub body: String,
    pub open: String,
    pub cancel: String,
}

impl Workspace {
    /// What `href`, clicked inside the document `id`, leads to.
    pub fn resolve_link(&self, id: Uuid, href: &str) -> Result<LinkTarget> {
        // The id is checked for every kind of link, external ones included.
        let document = self.shown_document(id)?;
        if let Some(fragment) = href.strip_prefix('#') {
            return Ok(anchor(fragment));
        }
        if let Some(scheme) = href_scheme(href) {
            return Ok(external(&scheme, href));
        }
        // Only the file matters: the fragment and query are dropped.
        let file = href.split(['#', '?']).next().unwrap_or_default();
        let target = resolve_href(document.path.parent().as_ref(), file);
        let Some(found) = target
            .map(|path| self.document_at(&path))
            .transpose()?
            .flatten()
        else {
            return Ok(LinkTarget::Unsupported);
        };
        Ok(LinkTarget::Document { id: found.id })
    }
}

/// A link to a heading of the same document, decoded to match its id.
fn anchor(fragment: &str) -> LinkTarget {
    let fragment = percent_decode_str(fragment).decode_utf8_lossy();
    LinkTarget::Anchor {
        fragment: fragment.into_owned(),
    }
}

/// The host an external link really leads to, as the confirmation shows it
/// (spec 07, "Diálogo Abrir link externo?").
pub fn external_link_host(url: &str) -> Option<String> {
    let parsed = url::Url::parse(url).ok()?;
    if parsed.scheme() == "mailto" {
        return mail_domain(parsed.path());
    }
    parsed.host_str().map(str::to_string)
}

/// The domain of the e-mail address in a `mailto:` path, as a host.
fn mail_domain(path: &str) -> Option<String> {
    let (_, domain) = path.rsplit_once('@')?;
    let decoded = percent_decode_str(domain).decode_utf8().ok()?;
    url::Host::parse(&decoded).ok().map(|host| host.to_string())
}

/// Web and e-mail addresses leave the app; any other scheme does nothing.
fn external(scheme: &str, href: &str) -> LinkTarget {
    match scheme {
        _ if href.len() > MAX_EXTERNAL_URL_BYTES => LinkTarget::Ignored,
        "http" | "https" | "mailto" => LinkTarget::External {
            url: href.to_string(),
        },
        _ => LinkTarget::Ignored,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_link_host_is_the_lowercase_host_of_an_https_url() {
        let host = external_link_host("https://Exemplo.ORG/Caminho?q=1");

        assert_eq!(host.as_deref(), Some("exemplo.org"));
    }

    #[test]
    fn external_link_host_ignores_user_info_before_the_at_sign() {
        let host = external_link_host("https://banco.com@golpe.com/entrar");

        assert_eq!(host.as_deref(), Some("golpe.com"));
    }

    #[test]
    fn external_link_host_of_international_domain_is_punycode() {
        let web = external_link_host("https://аpple.com/");
        let mail = external_link_host("mailto:ana@аpple.com");

        assert_eq!(web.as_deref(), Some("xn--pple-43d.com"));
        assert_eq!(mail.as_deref(), Some("xn--pple-43d.com"));
    }

    #[test]
    fn external_link_host_of_mailto_is_the_domain() {
        let host = external_link_host("mailto:Ana@Exemplo.org?subject=Oi");

        assert_eq!(host.as_deref(), Some("exemplo.org"));
    }
    use crate::Error;
    use crate::documents::test_docs::write_doc;
    use crate::workspace::test_env::TestEnv;

    fn indexed(workspace: &Workspace, path: &str) -> Uuid {
        let path = write_doc(workspace, path, b"texto");
        workspace.index_file(&path).unwrap().unwrap().id
    }

    #[test]
    fn web_and_mail_links_open_externally() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Notas/Doc.md");

        let targets = [
            "https://exemplo.org/a",
            "HTTP://x.org",
            "mailto:ana@exemplo.org",
        ]
        .map(|href| workspace.resolve_link(doc, href).unwrap());

        assert_eq!(
            targets,
            [
                "https://exemplo.org/a",
                "HTTP://x.org",
                "mailto:ana@exemplo.org"
            ]
            .map(|url| LinkTarget::External {
                url: url.to_string()
            })
        );
    }

    #[test]
    fn relative_link_to_workspace_document_opens_it() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Notas/Doc.md");
        let other = indexed(&workspace, "Outros/Ata.md");

        let target = workspace.resolve_link(doc, "../Outros/Ata.md").unwrap();

        assert_eq!(target, LinkTarget::Document { id: other });
    }

    #[test]
    fn relative_link_decodes_percent_escapes() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Notas/Doc.md");
        let other = indexed(&workspace, "Notas/Ata de reunião.md");

        let target = workspace
            .resolve_link(doc, "Ata%20de%20reuni%C3%A3o.md")
            .unwrap();

        assert_eq!(target, LinkTarget::Document { id: other });
    }

    #[test]
    fn relative_link_with_fragment_opens_the_document() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Notas/Doc.md");
        let other = indexed(&workspace, "Notas/Ata.md");

        let target = workspace.resolve_link(doc, "Ata.md#decisoes").unwrap();

        assert_eq!(target, LinkTarget::Document { id: other });
    }

    #[test]
    fn relative_link_to_other_file_is_unsupported() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Notas/Doc.md");
        write_doc(&workspace, "Notas/Planilha.xls", b"PK");

        let target = workspace.resolve_link(doc, "Planilha.xls").unwrap();

        assert_eq!(target, LinkTarget::Unsupported);
    }

    #[test]
    fn relative_link_escaping_workspace_is_unsupported() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Notas/Doc.md");

        let targets = ["../../fora.md", "/etc/passwd", "../.folio/folio.db"]
            .map(|href| workspace.resolve_link(doc, href).unwrap());

        assert_eq!(
            targets,
            [
                LinkTarget::Unsupported,
                LinkTarget::Unsupported,
                LinkTarget::Unsupported
            ]
        );
    }

    #[test]
    fn anchor_link_returns_fragment() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Notas/Doc.md");

        let target = workspace.resolve_link(doc, "#conclusao").unwrap();

        assert_eq!(
            target,
            LinkTarget::Anchor {
                fragment: "conclusao".to_string()
            }
        );
    }

    #[test]
    fn anchor_link_returns_percent_decoded_fragment() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Notas/Doc.md");

        let target = workspace
            .resolve_link(doc, "#introdu%C3%A7%C3%A3o")
            .unwrap();

        assert_eq!(
            target,
            LinkTarget::Anchor {
                fragment: "introdução".to_string()
            }
        );
    }

    #[test]
    fn link_with_other_scheme_is_ignored() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Notas/Doc.md");

        let targets = ["file:///etc/passwd", "javascript:alert(1)", "ftp://x.org"]
            .map(|href| workspace.resolve_link(doc, href).unwrap());

        assert_eq!(
            targets,
            [
                LinkTarget::Ignored,
                LinkTarget::Ignored,
                LinkTarget::Ignored
            ]
        );
    }

    #[test]
    fn web_link_of_unknown_document_fails() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let unknown = Uuid::from_u128(1);

        let result = workspace.resolve_link(unknown, "https://exemplo.org/a");

        assert!(matches!(result, Err(Error::DocumentNotFound(id)) if id == unknown));
    }

    #[test]
    fn web_link_over_the_length_cap_is_ignored() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Notas/Doc.md");
        let long = format!("https://exemplo.org/{}", "a".repeat(MAX_EXTERNAL_URL_BYTES));

        let target = workspace.resolve_link(doc, &long).unwrap();

        assert_eq!(target, LinkTarget::Ignored);
    }

    #[test]
    fn web_link_at_the_length_cap_opens_externally() {
        let env = TestEnv::new();
        let workspace = env.open_workspace();
        let doc = indexed(&workspace, "Notas/Doc.md");
        let prefix = "https://exemplo.org/";
        let url = format!(
            "{prefix}{}",
            "a".repeat(MAX_EXTERNAL_URL_BYTES - prefix.len())
        );

        let target = workspace.resolve_link(doc, &url).unwrap();

        assert_eq!(target, LinkTarget::External { url });
    }
}
