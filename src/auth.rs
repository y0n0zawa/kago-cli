//! Loads the token. The token value is never displayed.

use std::fmt;

use crate::error::Error;

const KEYRING_SERVICE: &str = "kago";
const KEYRING_USER: &str = "default";

/// Where the token was read from.
#[derive(Clone, Copy, Debug)]
pub enum TokenSource {
    Env,
    Keyring,
}

impl TokenSource {
    pub fn as_str(self) -> &'static str {
        match self {
            TokenSource::Env => "KAGO_TOKEN",
            TokenSource::Keyring => "keyring",
        }
    }
}

/// An API token. Its value is hidden even in Debug output.
pub struct Token {
    secret: String,
    source: TokenSource,
}

impl Token {
    fn parse(raw: &str, source: TokenSource) -> Result<Self, Error> {
        let token = raw.trim();
        if token.is_empty() {
            return Err(missing_token(None));
        }
        if !token.chars().all(|c| c.is_ascii_graphic()) {
            return Err(Error::Auth(
                "トークンに使えない文字が含まれています。発行されたトークンをそのまま設定してください。"
                    .to_string(),
            ));
        }
        Ok(Token {
            secret: token.to_string(),
            source,
        })
    }

    pub fn expose(&self) -> &str {
        &self.secret
    }

    pub fn source(&self) -> TokenSource {
        self.source
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(***)")
    }
}

/// Reads the token from KAGO_TOKEN, or from the OS keyring when it is not set.
pub fn load_token() -> Result<Token, Error> {
    if let Ok(value) = std::env::var("KAGO_TOKEN")
        && !value.trim().is_empty()
    {
        return Token::parse(&value, TokenSource::Env);
    }
    if keyring_disabled() {
        return Err(missing_token(None));
    }
    match keyring_entry().and_then(|entry| entry.get_password()) {
        Ok(value) => Token::parse(&value, TokenSource::Keyring),
        Err(keyring::Error::NoEntry) => Err(missing_token(None)),
        Err(err) => Err(missing_token(Some(err))),
    }
}

/// Saves the token in the OS keyring.
pub fn save_token(raw: &str) -> Result<(), Error> {
    if raw.trim().is_empty() {
        return Err(Error::Usage("トークンが入力されていません。".to_string()));
    }
    let token = Token::parse(raw, TokenSource::Keyring)?;
    require_keyring()?;
    keyring_entry()
        .and_then(|entry| entry.set_password(token.expose()))
        .map_err(|e| Error::Auth(format!("キーリングに保存できませんでした: {e}")))
}

/// Deletes the token from the keyring. Returns false when none was saved.
pub fn delete_token() -> Result<bool, Error> {
    require_keyring()?;
    match keyring_entry().and_then(|entry| entry.delete_credential()) {
        Ok(()) => Ok(true),
        Err(keyring::Error::NoEntry) => Ok(false),
        Err(e) => Err(Error::Auth(format!(
            "キーリングから削除できませんでした: {e}"
        ))),
    }
}

fn require_keyring() -> Result<(), Error> {
    if keyring_disabled() {
        return Err(Error::Usage(
            "環境変数 KAGO_NO_KEYRING が設定されているため、キーリングを使えません。".to_string(),
        ));
    }
    Ok(())
}

fn keyring_disabled() -> bool {
    std::env::var_os("KAGO_NO_KEYRING").is_some_and(|v| !v.is_empty())
}

fn keyring_entry() -> keyring::Result<keyring::Entry> {
    keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
}

fn missing_token(keyring_error: Option<keyring::Error>) -> Error {
    let mut message = "トークンが設定されていません。kago auth login でトークンを保存するか、環境変数 KAGO_TOKEN に設定してください。".to_string();
    if let Some(err) = keyring_error {
        message.push_str(&format!("（キーリングを読めませんでした: {err}）"));
    }
    Error::Auth(message)
}
