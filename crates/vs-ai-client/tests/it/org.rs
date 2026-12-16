//! The organization's own AI gateway (platform-ai-gateway, "Đăng nhập tài khoản tổ chức";
//! ADR-0005): set by the administrator, signed in to with the organization's account.

use vs_ai_client::{Kind, OrgGateway, Policy, Provider, Status, check};

use crate::mock::{Mock, Reply};
use crate::{open, temp_dir};

const SCHOOL: &str = "Trường Đại học Việt Nhật";

fn gateway(url: &str) -> OrgGateway {
    OrgGateway {
        name: SCHOOL.into(),
        url: url.into(),
        login_page: format!("{url}/dang-nhap"),
        model: Some("claude-cua-truong".into()),
    }
}

/// "Đăng nhập là dùng": the administrator's policy names the gateway, its page and its model;
/// an address that would send text in the open is not taken.
#[test]
fn the_organizations_gateway_is_read_from_its_policy() {
    let p = Policy::from_json(
        r#"{"mode":"any","gateway":{"name":"Trường Đại học Việt Nhật","url":"https://ai.truong.edu.vn/v1",
            "login_page":"https://ai.truong.edu.vn/dang-nhap","model":"claude-cua-truong"}}"#,
    );
    assert_eq!(
        p.gateway,
        Some(gateway("https://ai.truong.edu.vn/v1")).map(|mut g| {
            g.login_page = "https://ai.truong.edu.vn/dang-nhap".into();
            g
        })
    );
    let (provider, page) = p.gateway_provider().expect("a gateway");
    assert_eq!(
        (provider.kind, provider.url()),
        (Kind::Gateway, "https://ai.truong.edu.vn/v1")
    );
    assert_eq!(page, "https://ai.truong.edu.vn/dang-nhap");

    let open_air = Policy::from_json(
        r#"{"gateway":{"name":"Trường","url":"http://ai.truong.edu.vn/v1","login_page":"http://ai.truong.edu.vn/dang-nhap"}}"#,
    );
    assert_eq!(open_air.gateway, None);
    assert_eq!(Policy::from_json(r#"{"mode":"any"}"#).gateway, None);
}

/// "Chỉ cổng của tổ chức": even where only Claude is allowed, the organization's own gateway is;
/// a gateway at another address is not.
#[test]
fn only_the_organizations_own_gateway_is_allowed() {
    let mut p = Policy::from_values("only", "anthropic", false, true);
    p.gateway = Some(gateway("https://ai.truong.edu.vn/v1"));
    let ours = Provider::at(Kind::Gateway, "https://ai.truong.edu.vn/v1").expect("an address");
    let other = Provider::at(Kind::Gateway, "https://ai.khac.vn/v1").expect("an address");
    assert!(p.allows(&ours));
    assert!(!p.allows(&other));
    let mut off = Policy::off();
    off.gateway = p.gateway.clone();
    assert!(!off.allows(&ours));
}

/// "Đăng nhập là dùng": after signing in, the session works with the organization's model.
#[test]
fn a_session_at_the_gateway_uses_the_organizations_model() {
    let mock = Mock::new(|r| {
        if r.line.contains("/models") {
            return Reply::json(
                200,
                r#"{"data":[{"id":"claude-cua-truong"},{"id":"gpt-cua-truong"}]}"#,
            );
        }
        Reply::json(404, "{}")
    });
    let policy = Policy {
        gateway: Some(gateway(&mock.url)),
        ..Policy::default()
    };
    let (provider, _) = policy.gateway_provider().expect("a gateway");
    let session = Some(vs_ai_client::Secret::new("phien-dang-nhap-cua-sinh-vien"));
    let checked = check(&provider, session).expect("models");
    let mut ai = open(&temp_dir(), policy);
    ai.connect(&checked, "claude-cua-truong")
        .expect("connected");
    assert!(matches!(ai.status(), Status::Ready { .. }));
}
