use crate::infra::secrets::{get_secret_or, EnvVar};
use crate::services::{Context, Injectable};
use crate::types::{Error, Result};
use log::{debug, error, info};
use reqwest::header::{HeaderMap, HeaderValue};
use serde::Deserialize;

const ACCEPT_LANGUAGE: &str = "en-US,en;q=0.5";

#[derive(Debug, Deserialize)]
pub struct AddressInfo {
    road: Option<String>,
    house_number: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ResponsePayload {
    address: AddressInfo,
}

pub struct NominatimClient {
    http: reqwest::Client,
    user_agent: String,
    referrer: String,
}

impl NominatimClient {
    pub fn new(user_agent: String, referrer: String) -> Self {
        let http = reqwest::Client::new();
        Self {
            http,
            user_agent,
            referrer,
        }
    }

    pub async fn get_address(&self, lat: f64, lon: f64) -> Result<Option<String>> {
        // Nominatim only returns building numbers at zoom>=18, but at that zoom it often
        // takes street names from the closest bigger building, which can have an address
        // from the adjacent street.  We fix zoom at 16 to get reliable street-level results
        // and avoid that building-address confusion.  Building numbers are resolved by Photon.
        let zoom = 16;
        let url = format!(
            "https://nominatim.openstreetmap.org/reverse?format=json&lat={lat}&lon={lon}&zoom={zoom}&addressdetails=1"
        );

        debug!("Requesting address from Nominatim: {url}");

        let mut headers = HeaderMap::new();
        headers.insert(
            "User-Agent",
            HeaderValue::from_str(&self.user_agent).unwrap_or(HeaderValue::from_static("TreeMap")),
        );
        headers.insert(
            "Referer",
            HeaderValue::from_str(&self.referrer).unwrap_or(HeaderValue::from_static(
                "https://github.com/umonkey/treemap",
            )),
        );
        headers.insert("Accept-Language", HeaderValue::from_static(ACCEPT_LANGUAGE));

        let response = match self.http.get(&url).headers(headers).send().await {
            Ok(response) => response,

            Err(e) => {
                error!("Error contacting Nominatim: {e}");
                return Err(Error::AddressNotFound);
            }
        };

        if response.status() != 200 {
            error!("Nominatim query failed with status: {}", response.status());
            return Err(Error::AddressNotFound);
        }

        let json = match response.json::<ResponsePayload>().await {
            Ok(json) => json,

            Err(e) => {
                error!("Error parsing Nominatim response: {e:?}");
                return Err(Error::AddressNotFound);
            }
        };

        let address = match (json.address.road, json.address.house_number) {
            (Some(road), _) => road,
            (None, _) => {
                info!("Could not resolve {lat},{lon} to an address.");
                return Ok(None);
            }
        };

        info!("Resolved {lat},{lon} at zoom {zoom} as: {address}");
        Ok(Some(address))
    }
}

impl Default for NominatimClient {
    fn default() -> Self {
        Self::new(
            "TreeMap".to_string(),
            "https://github.com/umonkey/treemap/".to_string(),
        )
    }
}

impl Injectable for NominatimClient {
    fn inject(_ctx: &dyn Context) -> Result<Self> {
        let app_contact = get_secret_or(EnvVar::AppContact, "https://github.com/umonkey/treemap");
        let user_agent = format!("TreeMap/{} ({})", env!("CARGO_PKG_VERSION"), app_contact);

        Ok(Self::new(user_agent, app_contact))
    }
}
