//! Decides what chat may see. Everything is blocked unless a rule here allows it.

use std::collections::HashSet;
use url::Url;

/// The window in front, as the system describes it, without looking at its contents.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrontWindow {
    pub app_id: String,
    pub app_name: String,
    pub pid: i32,
    pub window_id: u32,
    pub title: String,
    pub bounds: Bounds,
    /// The app can open web pages, so its content depends on the page.
    pub is_browser: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The page showing in a browser window.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub url: String,
    pub title: String,
    pub private: bool,
}

/// Why chat can't see something, worded for the person reading it.
pub type Reason = &'static str;

pub const NOT_ALLOWED: Reason = "app not allowed";
pub const PASSWORD_MANAGER: Reason = "password manager";
pub const EMAIL_APP: Reason = "email app";
pub const UNSUPPORTED_BROWSER: Reason = "browser not supported yet";
pub const PRIVATE_WINDOW: Reason = "private window";
pub const EMAIL: Reason = "email page";
pub const BANKING: Reason = "banking page";
pub const SIGN_IN: Reason = "sign-in or payment page";
pub const PASSWORD_FIELD: Reason = "password field in use";
pub const SENSITIVE_TITLE: Reason = "window looks sensitive";
pub const UNKNOWN_PAGE: Reason = "couldn't check this page";

/// Browsers that reliably tell us the page address and whether a window is private.
pub const CHROME: &str = "com.google.Chrome";
pub const HELIUM: &str = "net.imput.helium";

pub fn is_supported_browser(app_id: &str) -> bool {
    matches!(app_id, CHROME | HELIUM)
}

/// Registers to open web links, but is a coding tool. Still blocked until allowed.
const NOT_BROWSERS: &[&str] = &["com.t3tools.t3code"];

const PASSWORD_MANAGERS: &[&str] = &[
    "com.1password",
    "com.agilebits.onepassword",
    "com.bitwarden",
    "com.lastpass",
    "com.dashlane",
    "com.apple.Passwords",
    "com.apple.keychainaccess",
    "org.keepassxc",
    "me.proton.pass",
    "com.nordpass",
    "in.sinew.Enpass",
];

const EMAIL_APPS: &[&str] = &[
    "com.apple.mail",
    "com.microsoft.Outlook",
    "com.readdle.smartemail",
    "com.superhuman",
    "org.mozilla.thunderbird",
    "com.airmailapp",
    "it.bloop.airmail",
    "com.mimestream",
    "ch.protonmail",
];

const BROWSERS: &[&str] = &[
    "com.google.Chrome",
    "net.imput.helium",
    "org.chromium",
    "com.apple.Safari",
    "org.mozilla",
    "com.microsoft.edgemac",
    "com.brave",
    "com.operasoftware",
    "com.vivaldi",
    "company.thebrowser",
    "com.kagi",
    "com.duckduckgo",
    "org.torproject",
    "app.zen-browser",
    "ai.perplexity",
    "com.openai.atlas",
];

/// One of `families` itself, or anything beneath it such as a beta or an installed web app.
fn in_family(app_id: &str, families: &[&str]) -> bool {
    let id = app_id.to_ascii_lowercase();
    families.iter().any(|f| id.starts_with(&f.to_ascii_lowercase()))
}

/// Apps that can't be allowed at all.
pub fn never_allowed(app_id: &str, is_browser: bool) -> Option<Reason> {
    if in_family(app_id, PASSWORD_MANAGERS) {
        Some(PASSWORD_MANAGER)
    } else if in_family(app_id, EMAIL_APPS) {
        Some(EMAIL_APP)
    } else if !is_supported_browser(app_id)
        && ((is_browser && !NOT_BROWSERS.contains(&app_id)) || in_family(app_id, BROWSERS))
    {
        Some(UNSUPPORTED_BROWSER)
    } else {
        None
    }
}

/// First check, before anything asks a browser about its page.
pub fn check_window(window: &FrontWindow, allowed: &HashSet<String>, secure_input: bool) -> Result<(), Reason> {
    if let Some(reason) = never_allowed(&window.app_id, window.is_browser) {
        return Err(reason);
    }
    if !allowed.contains(&window.app_id) {
        return Err(NOT_ALLOWED);
    }
    if secure_input {
        return Err(PASSWORD_FIELD);
    }
    let title = window.title.to_lowercase();
    const SENSITIVE: &[&str] = &[
        "password",
        "passphrase",
        "private key",
        "credentials",
        "secrets",
        ".env",
        "id_rsa",
    ];
    if SENSITIVE.iter().any(|word| title.contains(word)) {
        return Err(SENSITIVE_TITLE);
    }
    Ok(())
}

/// Second check, for browsers. A page we couldn't read is a page we don't capture.
pub fn check_page(page: Option<&Page>) -> Result<(), Reason> {
    let page = page.ok_or(UNKNOWN_PAGE)?;
    if page.private {
        return Err(PRIVATE_WINDOW);
    }
    let url = Url::parse(&page.url).map_err(|_| UNKNOWN_PAGE)?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(UNKNOWN_PAGE);
    }
    let host = url
        .host_str()
        .ok_or(UNKNOWN_PAGE)?
        .trim_end_matches('.')
        .to_ascii_lowercase();
    let title = page.title.to_lowercase();
    let address = format!("{}/{}", url.path(), url.fragment().unwrap_or("")).to_lowercase();

    if is_email(&host, &address, &title) {
        Err(EMAIL)
    } else if is_banking(&host, &title) {
        Err(BANKING)
    } else if is_sign_in(&host, &address, &title) {
        Err(SIGN_IN)
    } else {
        Ok(())
    }
}

fn on_site(host: &str, sites: &[&str]) -> bool {
    sites
        .iter()
        .any(|s| host == *s || host.strip_suffix(s).is_some_and(|rest| rest.ends_with('.')))
}

fn has_label(host: &str, labels: &[&str]) -> bool {
    host.split('.').any(|label| labels.contains(&label))
}

fn is_email(host: &str, address: &str, title: &str) -> bool {
    const SITES: &[&str] = &[
        "fastmail.com",
        "hey.com",
        "tuta.com",
        "tutanota.com",
        "superhuman.com",
        "gmx.com",
        "gmx.net",
    ];
    on_site(host, SITES)
        || has_label(host, &["mail", "webmail", "email", "inbox", "outlook", "owa", "gmail"])
        || (on_site(host, &["icloud.com"]) && address.starts_with("/mail"))
        || ["inbox (", "gmail", "- outlook"].iter().any(|t| title.contains(t))
}

fn is_banking(host: &str, title: &str) -> bool {
    const SITES: &[&str] = &[
        "chase.com",
        "wellsfargo.com",
        "citi.com",
        "capitalone.com",
        "americanexpress.com",
        "discover.com",
        "usaa.com",
        "schwab.com",
        "fidelity.com",
        "vanguard.com",
        "robinhood.com",
        "etrade.com",
        "ally.com",
        "sofi.com",
        "chime.com",
        "navyfederal.org",
        "pnc.com",
        "truist.com",
        "paypal.com",
        "venmo.com",
        "cash.app",
        "wise.com",
        "revolut.com",
        "monzo.com",
        "coinbase.com",
        "kraken.com",
        "binance.com",
        "natwest.com",
        "nationwide.co.uk",
        "td.com",
        "bmo.com",
        "cibc.com",
        "tangerine.ca",
        "desjardins.com",
        "simplii.com",
        "wealthsimple.com",
        "questrade.com",
        "interac.ca",
        "westpac.com.au",
        "anz.com",
        "nab.com.au",
        "plaid.com",
        "dashboard.stripe.com",
    ];
    on_site(host, SITES)
        || has_label(
            host,
            &["hsbc", "barclays", "santander", "ing", "bbva", "lloyds", "halifax"],
        )
        || host
            .split('.')
            .any(|label| label.contains("bank") || label.contains("creditunion"))
        || title.contains("online banking")
}

fn is_sign_in(host: &str, address: &str, title: &str) -> bool {
    const HOSTS: &[&str] = &[
        "login",
        "signin",
        "auth",
        "accounts",
        "sso",
        "idp",
        "passwords",
        "password",
        "vault",
    ];
    const ANYWHERE: &[&str] = &[
        "login",
        "logon",
        "signin",
        "signup",
        "password",
        "passwd",
        "credential",
        "checkout",
    ];
    const WHOLE: &[&str] = &[
        "2fa",
        "mfa",
        "otp",
        "sso",
        "oauth",
        "authorize",
        "payment",
        "payments",
        "billing",
    ];
    let address = address.replace(['-', '_'], "");
    has_label(host, HOSTS)
        || ANYWHERE.iter().any(|w| address.contains(w))
        || address.split('/').any(|part| WHOLE.contains(&part))
        || ["password", "sign in", "log in", "sign up"]
            .iter()
            .any(|t| title.contains(t))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(app_id: &str) -> FrontWindow {
        FrontWindow {
            app_id: app_id.into(),
            ..Default::default()
        }
    }
    fn allow(ids: &[&str]) -> HashSet<String> {
        ids.iter().map(|s| s.to_string()).collect()
    }
    fn page(url: &str) -> Result<(), Reason> {
        check_page(Some(&Page {
            url: url.into(),
            title: String::new(),
            private: false,
        }))
    }

    #[test]
    fn apps_are_blocked_until_allowed() {
        let fl = window("com.image-line.flstudio");
        assert_eq!(check_window(&fl, &allow(&[]), false), Err(NOT_ALLOWED));
        assert_eq!(check_window(&fl, &allow(&["com.other"]), false), Err(NOT_ALLOWED));
        assert_eq!(check_window(&fl, &allow(&["com.image-line.flstudio"]), false), Ok(()));
    }

    #[test]
    fn an_app_without_an_id_is_blocked() {
        assert_eq!(
            check_window(&window(""), &allow(&["com.other"]), false),
            Err(NOT_ALLOWED)
        );
    }

    #[test]
    fn some_apps_stay_blocked_even_if_allowed() {
        for (id, reason) in [
            ("com.1password.1password", PASSWORD_MANAGER),
            ("com.apple.Passwords", PASSWORD_MANAGER),
            ("com.apple.mail", EMAIL_APP),
            ("com.apple.Safari", UNSUPPORTED_BROWSER),
            ("org.mozilla.firefox", UNSUPPORTED_BROWSER),
            ("com.google.Chrome.canary", UNSUPPORTED_BROWSER),
            // A site installed as an app, which could be Gmail.
            (
                "com.google.Chrome.app.fmgjjmmmlfnkbppncabfkddbjimcfncm",
                UNSUPPORTED_BROWSER,
            ),
        ] {
            assert_eq!(check_window(&window(id), &allow(&[id]), false), Err(reason), "{id}");
        }
        let t3 = FrontWindow {
            is_browser: true,
            ..window("com.t3tools.t3code")
        };
        assert_eq!(check_window(&t3, &allow(&[]), false), Err(NOT_ALLOWED));
        assert_eq!(check_window(&t3, &allow(&["com.t3tools.t3code"]), false), Ok(()));
        let unheard_of = FrontWindow {
            is_browser: true,
            ..window("com.new.browser")
        };
        assert_eq!(
            check_window(&unheard_of, &allow(&["com.new.browser"]), false),
            Err(UNSUPPORTED_BROWSER)
        );
    }

    #[test]
    fn password_entry_and_sensitive_titles_are_blocked() {
        let ok = allow(&["com.code"]);
        assert_eq!(check_window(&window("com.code"), &ok, true), Err(PASSWORD_FIELD));
        for title in [".env.local - app", "Change Password", "id_rsa"] {
            let w = FrontWindow {
                title: title.into(),
                ..window("com.code")
            };
            assert_eq!(check_window(&w, &ok, false), Err(SENSITIVE_TITLE), "{title}");
        }
    }

    #[test]
    fn unknown_and_private_pages_are_blocked() {
        assert_eq!(check_page(None), Err(UNKNOWN_PAGE));
        for url in [
            "",
            "not a url",
            "chrome://settings/passwords",
            "file:///Users/me/a.pdf",
            "about:blank",
        ] {
            assert_eq!(page(url), Err(UNKNOWN_PAGE), "{url}");
        }
        let private = Page {
            url: "https://example.com".into(),
            title: String::new(),
            private: true,
        };
        assert_eq!(check_page(Some(&private)), Err(PRIVATE_WINDOW));
    }

    #[test]
    fn sensitive_pages_are_blocked() {
        for (url, reason) in [
            ("https://mail.google.com/mail/u/0/#inbox", EMAIL),
            ("https://outlook.office.com/", EMAIL),
            ("https://www.icloud.com/mail/", EMAIL),
            ("https://webmail.example.org", EMAIL),
            ("https://secure.chase.com/web", BANKING),
            ("https://www.PayPal.com/myaccount", BANKING),
            ("https://www.bankofamerica.com./", BANKING),
            ("https://www.hsbc.co.uk/", BANKING),
            ("https://accounts.google.com/v3", SIGN_IN),
            ("https://github.com/login", SIGN_IN),
            ("https://example.com/account/reset-password", SIGN_IN),
            ("https://example.com/#/sign-in", SIGN_IN),
            ("https://shop.example.com/checkout/2", SIGN_IN),
            ("https://example.com/settings/billing", SIGN_IN),
        ] {
            assert_eq!(page(url), Err(reason), "{url}");
        }
        let titled = Page {
            url: "https://intranet.example.com/x".into(),
            title: "Sign in to continue".into(),
            private: false,
        };
        assert_eq!(check_page(Some(&titled)), Err(SIGN_IN));
    }

    #[test]
    fn ordinary_pages_are_allowed() {
        for url in [
            "https://docs.google.com/document/d/abc/edit",
            "https://www.figma.com/design/abc",
            "https://github.com/someone/project/pull/12",
            "http://localhost:3000/",
            "https://purchase.community/",
            "https://en.wikipedia.org/wiki/Sampling_(music)",
        ] {
            assert_eq!(page(url), Ok(()), "{url}");
        }
    }
}
