use std::fmt;

#[derive(Debug)]
pub enum Error {
    Usage(String),
    Auth(String),
    Api(String),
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
