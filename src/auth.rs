use crate::error::Error;

const KEYRING_SERVICE: &str = "kago";
const KEYRING_USER: &str = "default";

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

pub fn load_token() -> Result<Token, Error> {
    if let Ok(value) = std::env::var("KAGO_TOKEN")
        && !value.trim().is_empty()
    {
        return Token::parse(&value, TokenSource::Env);
    }
    if keyring_disabled() {
        return Err(missing_token(None));
    }
    match read_secret(&Keyring) {
        Ok(Some(value)) => Token::parse(&value, TokenSource::Keyring),
        Ok(None) => Err(missing_token(None)),
        Err(err) => Err(missing_token(Some(err))),
    }
}

pub fn save_token(raw: &str) -> Result<(), Error> {
    if raw.trim().is_empty() {
        return Err(Error::Usage("トークンが入力されていません。".to_string()));
    }
    let token = Token::parse(raw, TokenSource::Keyring)?;
    require_keyring()?;
    write_secret(&Keyring, token.expose())
        .map_err(|e| Error::Auth(format!("キーリングに保存できませんでした: {e}")))
}

pub enum Deleted {
    Removed,
    NotFound,
}

pub fn delete_token() -> Result<Deleted, Error> {
    require_keyring()?;
    match delete_secret(&Keyring) {
        Ok(true) => Ok(Deleted::Removed),
        Ok(false) => Ok(Deleted::NotFound),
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

fn missing_token(keyring_error: Option<keyring::Error>) -> Error {
    let mut message = "トークンが設定されていません。kago auth login でトークンを保存するか、環境変数 KAGO_TOKEN に設定してください。".to_string();
    if let Some(err) = keyring_error {
        message.push_str(&format!("（キーリングを読めませんでした: {err}）"));
    }
    Error::Auth(message)
}

/// Windows Credential Manager holds at most 2560 bytes per credential.
const CHUNK_LEN: usize = 2560;

trait SecretStore {
    fn get(&self, user: &str) -> keyring::Result<Option<Vec<u8>>>;
    fn set(&self, user: &str, secret: &[u8]) -> keyring::Result<()>;
    fn delete(&self, user: &str) -> keyring::Result<bool>;
}

/// The first chunk keeps the v0.1.0 name, so `default`, `default.2`, `default.3`, ...
fn chunk_user(index: usize) -> String {
    if index == 0 {
        KEYRING_USER.to_string()
    } else {
        format!("{KEYRING_USER}.{}", index + 1)
    }
}

fn write_secret(store: &impl SecretStore, token: &str) -> keyring::Result<()> {
    let chunks: Vec<&[u8]> = token.as_bytes().chunks(CHUNK_LEN).collect();
    for (index, chunk) in chunks.iter().enumerate() {
        store.set(&chunk_user(index), chunk)?;
    }
    let mut index = chunks.len();
    while store.delete(&chunk_user(index))? {
        index += 1;
    }
    Ok(())
}

fn read_secret(store: &impl SecretStore) -> keyring::Result<Option<String>> {
    let Some(first) = store.get(KEYRING_USER)? else {
        return Ok(None);
    };
    let mut bytes = decode(first);
    let mut index = 1;
    while let Some(chunk) = store.get(&chunk_user(index))? {
        bytes.extend(chunk);
        index += 1;
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|e| keyring::Error::BadEncoding(e.into_bytes()))
}

/// v0.1.0 saved the token with set_password, which Windows stores as UTF-16LE.
/// A token is ASCII, so a zero byte means UTF-16.
fn decode(secret: Vec<u8>) -> Vec<u8> {
    if !secret.contains(&0) || !secret.len().is_multiple_of(2) {
        return secret;
    }
    let units: Vec<u16> = secret
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes(*pair))
        .collect();
    String::from_utf16_lossy(&units).into_bytes()
}

fn delete_secret(store: &impl SecretStore) -> keyring::Result<bool> {
    let mut index = 0;
    while store.delete(&chunk_user(index))? {
        index += 1;
    }
    Ok(index > 0)
}

struct Keyring;

impl SecretStore for Keyring {
    fn get(&self, user: &str) -> keyring::Result<Option<Vec<u8>>> {
        match keyring::Entry::new(KEYRING_SERVICE, user)?.get_secret() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(e),
        }
    }
    fn set(&self, user: &str, secret: &[u8]) -> keyring::Result<()> {
        keyring::Entry::new(KEYRING_SERVICE, user)?.set_secret(secret)
    }
    fn delete(&self, user: &str) -> keyring::Result<bool> {
        match keyring::Entry::new(KEYRING_SERVICE, user)?.delete_credential() {
            Ok(()) => Ok(true),
            Err(keyring::Error::NoEntry) => Ok(false),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    /// Rejects secrets over CHUNK_LEN bytes, like Windows Credential Manager.
    #[derive(Default)]
    struct LimitedStore(RefCell<BTreeMap<String, Vec<u8>>>);

    impl SecretStore for LimitedStore {
        fn get(&self, user: &str) -> keyring::Result<Option<Vec<u8>>> {
            Ok(self.0.borrow().get(user).cloned())
        }
        fn set(&self, user: &str, secret: &[u8]) -> keyring::Result<()> {
            if secret.len() > CHUNK_LEN {
                return Err(keyring::Error::TooLong(
                    "secret".to_string(),
                    CHUNK_LEN as u32,
                ));
            }
            self.0
                .borrow_mut()
                .insert(user.to_string(), secret.to_vec());
            Ok(())
        }
        fn delete(&self, user: &str) -> keyring::Result<bool> {
            Ok(self.0.borrow_mut().remove(user).is_some())
        }
    }

    fn token(len: usize) -> String {
        (0..len).map(|i| (b'A' + (i % 26) as u8) as char).collect()
    }

    #[test]
    fn a_token_longer_than_one_credential_round_trips() {
        let store = LimitedStore::default();
        let long = token(CHUNK_LEN * 2 + 100);
        write_secret(&store, &long).unwrap();
        assert_eq!(read_secret(&store).unwrap().as_deref(), Some(long.as_str()));
    }

    #[test]
    fn a_token_that_fits_is_stored_as_one_utf8_credential() {
        let store = LimitedStore::default();
        let t = token(CHUNK_LEN);
        write_secret(&store, &t).unwrap();
        let entries = store.0.borrow();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries.get(KEYRING_USER).unwrap(), t.as_bytes());
    }

    #[test]
    fn saving_a_shorter_token_removes_the_old_extra_chunks() {
        let store = LimitedStore::default();
        write_secret(&store, &token(CHUNK_LEN * 3)).unwrap();
        write_secret(&store, "short").unwrap();
        assert_eq!(read_secret(&store).unwrap().as_deref(), Some("short"));
        assert_eq!(store.0.borrow().len(), 1);
    }

    #[test]
    fn a_token_saved_as_utf16_by_v0_1_0_still_reads() {
        let store = LimitedStore::default();
        let utf16: Vec<u8> = "abc.DEF-123"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        store.set(KEYRING_USER, &utf16).unwrap();
        assert_eq!(read_secret(&store).unwrap().as_deref(), Some("abc.DEF-123"));
    }

    #[test]
    fn reading_with_nothing_saved_gives_none() {
        assert_eq!(read_secret(&LimitedStore::default()).unwrap(), None);
    }

    #[test]
    fn deleting_removes_every_chunk() {
        let store = LimitedStore::default();
        write_secret(&store, &token(CHUNK_LEN * 2 + 1)).unwrap();
        assert!(delete_secret(&store).unwrap());
        assert!(store.0.borrow().is_empty());
        assert!(!delete_secret(&store).unwrap());
    }
}
