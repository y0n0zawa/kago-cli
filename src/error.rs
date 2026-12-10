use std::fmt;

/// Why kago failed. Each kind has its own exit code.
#[derive(Debug)]
pub enum Error {
    /// The arguments or input are invalid.
    Usage(String),
    /// There is no token, or the API rejected authentication.
    Auth(String),
    /// The API returned an error.
    Api(String),
    /// Could not connect to the API.
    Network(String),
}

impl Error {
    pub fn exit_code(&self) -> u8 {
        match self {
            Error::Usage(_) => 2,
            Error::Auth(_) => 3,
            Error::Api(_) => 4,
            Error::Network(_) => 5,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Error::Usage(m) | Error::Auth(m) | Error::Api(m) | Error::Network(m) => m,
        };
        f.write_str(message)
    }
}
