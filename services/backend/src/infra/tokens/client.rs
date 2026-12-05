use super::types::TokenClaims;
use crate::infra::secrets::{require_secret, EnvVar};
use crate::services::{Context, Injectable};
use crate::types::Result;
use jsonwebtoken::errors::ErrorKind;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use log::{debug, error};

#[derive(Clone)]
pub struct TokenService {
    sym_enc: EncodingKey,
    sym_dec: DecodingKey,
}

impl TokenService {
    pub fn new(secret: String) -> Self {
        Self {
            sym_enc: EncodingKey::from_secret(secret.as_ref()),
            sym_dec: DecodingKey::from_secret(secret.as_ref()),
        }
    }

    pub fn encode(&self, claims: &TokenClaims) -> Result<String> {
        encode(&Header::default(), claims, &self.sym_enc).map_err(|e| e.into())
    }

    #[allow(unused)]
    pub fn decode(&self, encoded: &str) -> Result<TokenClaims> {
        match decode::<TokenClaims>(encoded, &self.sym_dec, &Validation::default()) {
            Ok(token) => Ok(token.claims),

            Err(e) => {
                match e.kind() {
                    ErrorKind::ExpiredSignature => {
                        debug!("Token expired: {e}");
                    }
                    _ => {
                        error!("Error decoding token: {e}");
                    }
                }

                debug!("Token payload: {encoded}");
                Err(e.into())
            }
        }
    }
}

impl Injectable for TokenService {
    fn inject(_ctx: &dyn Context) -> Result<Self> {
        let jwt_secret = require_secret(EnvVar::JwtSecret)?;

        Ok(Self::new(jwt_secret))
    }
}
