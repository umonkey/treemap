use std::borrow::Cow;
use url::Url;

/// A point extracted from a map link.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapLocation {
    pub lat: f64,
    pub lon: f64,
}

/// Result of scanning a message for a map link.
#[derive(Debug)]
pub struct ParsedMapText<'a> {
    pub location: Option<MapLocation>,
    pub has_map_link: bool,
    pub description: Cow<'a, str>,
}

/// Punctuation trimmed from both ends of a whitespace-separated token before
/// it is treated as a URL candidate.
const TOKEN_PUNCTUATION: &[char] = &['.', ',', ';', ')', ']', '>', '"', '\''];

const GOOGLE_QUERY_KEYS: &[&str] = &["q", "ll", "query", "center", "destination", "daddr"];
const YANDEX_QUERY_KEYS: &[&str] = &["whatshere[point]", "pt", "ll"];

#[derive(Debug, Clone, Copy)]
enum Provider {
    Google,
    Yandex,
    Osm,
}

/// Extract a location from any supported map link in the text.
///
/// Tokens without a recognized map host are kept as the description. When no
/// map link is present the original text is returned borrowed and untouched.
pub fn parse_map_text(text: &str) -> ParsedMapText<'_> {
    let mut location = None;
    let mut has_map_link = false;
    let mut words: Vec<&str> = Vec::new();

    for token in text.split_whitespace() {
        let candidate = token.trim_matches(TOKEN_PUNCTUATION);

        match map_token(candidate) {
            Some(parsed) => {
                has_map_link = true;

                if location.is_none() {
                    location = parsed;
                }
            }
            None => words.push(token),
        }
    }

    let description = if has_map_link {
        Cow::Owned(words.join(" "))
    } else {
        Cow::Borrowed(text)
    };

    ParsedMapText {
        location,
        has_map_link,
        description,
    }
}

/// Returns the parsed location for a recognized map link, or `None` when the
/// token is not a map link at all. The inner option is empty when the link is
/// recognized but carries no usable coordinates.
fn map_token(token: &str) -> Option<Option<MapLocation>> {
    let url = Url::parse(token)
        .or_else(|_| Url::parse(&format!("https://{}", token)))
        .ok()?;
    let provider = provider_for(url.host_str()?)?;

    Some(location_from_url(provider, &url))
}

fn provider_for(host: &str) -> Option<Provider> {
    let host = host.to_ascii_lowercase();
    let host = host.trim_end_matches('.');
    let host = host
        .strip_prefix("www.")
        .or_else(|| host.strip_prefix("maps."))
        .unwrap_or(host);

    if host == "goo.gl" || host == "app.goo.gl" || host == "google" || host.starts_with("google.") {
        return Some(Provider::Google);
    }
    if host == "yandex" || host.starts_with("yandex.") {
        return Some(Provider::Yandex);
    }
    if host == "openstreetmap.org" || host == "osm.org" {
        return Some(Provider::Osm);
    }

    None
}

fn location_from_url(provider: Provider, url: &Url) -> Option<MapLocation> {
    match provider {
        Provider::Google => google_location(url),
        Provider::Yandex => yandex_location(url),
        Provider::Osm => osm_location(url),
    }
}

/// Google links are `lat,lon` in `!3d`/`!4d` data markers, an `@lat,lon,zoomz`
/// path segment, or one of several query keys.
fn google_location(url: &Url) -> Option<MapLocation> {
    data_markers(url.as_str())
        .or_else(|| at_segment(url))
        .or_else(|| {
            GOOGLE_QUERY_KEYS
                .iter()
                .find_map(|key| query_value(url, key).and_then(|v| lat_lon_pair(&v)))
        })
}

/// Yandex links are `lon,lat` in `whatshere[point]`, `pt`, or `ll`.
fn yandex_location(url: &Url) -> Option<MapLocation> {
    YANDEX_QUERY_KEYS
        .iter()
        .find_map(|key| query_value(url, key).and_then(|v| lon_lat_pair(&v)))
}

/// OSM links are `lat,lon` in a `#map=zoom/lat/lon` fragment, `mlat`/`mlon`,
/// or `lat`/`lon`.
fn osm_location(url: &Url) -> Option<MapLocation> {
    map_fragment(url)
        .or_else(|| {
            let lat = query_value(url, "mlat")?.trim().parse::<f64>().ok()?;
            let lon = query_value(url, "mlon")?.trim().parse::<f64>().ok()?;

            validated(lat, lon)
        })
        .or_else(|| {
            let lat = query_value(url, "lat")?.trim().parse::<f64>().ok()?;
            let lon = query_value(url, "lon")?.trim().parse::<f64>().ok()?;

            validated(lat, lon)
        })
}

fn data_markers(text: &str) -> Option<MapLocation> {
    let lat = after_marker(text, "!3d")?;
    let lon = after_marker(text, "!4d")?;

    validated(lat, lon)
}

fn after_marker(text: &str, marker: &str) -> Option<f64> {
    let start = text.find(marker)? + marker.len();

    leading_number(&text[start..])
}

fn at_segment(url: &Url) -> Option<MapLocation> {
    let segment = url.path().split('/').find(|part| part.starts_with('@'))?;

    lat_lon_pair(segment.strip_prefix('@')?)
}

fn map_fragment(url: &Url) -> Option<MapLocation> {
    let fragment = url.fragment()?;
    let coordinates = fragment.strip_prefix("map=")?;
    let mut parts = coordinates.split('/');
    let _zoom = parts.next()?;
    let lat = parts.next()?.parse::<f64>().ok()?;
    let lon = parts.next()?.parse::<f64>().ok()?;

    validated(lat, lon)
}

fn query_value(url: &Url, key: &str) -> Option<String> {
    url.query_pairs()
        .find(|(part, _)| part.eq_ignore_ascii_case(key))
        .map(|(_, value)| value.into_owned())
}

/// Parses a `lat,lon` pair, tolerating a `loc:` prefix and a trailing place
/// name such as `40.19,44.56 (Yerevan)` or a zoom suffix.
fn lat_lon_pair(value: &str) -> Option<MapLocation> {
    let value = strip_loc_prefix(value);
    let (lat, rest) = value.split_once(',')?;
    let lat = leading_number(lat)?;
    let lon = leading_number(rest)?;

    validated(lat, lon)
}

/// Parses a `lon,lat` pair, as used by Yandex query parameters.
fn lon_lat_pair(value: &str) -> Option<MapLocation> {
    let (lon, rest) = value.trim().split_once(',')?;
    let lon = leading_number(lon)?;
    let lat = leading_number(rest)?;

    validated(lat, lon)
}

fn strip_loc_prefix(value: &str) -> &str {
    let value = value.trim();

    value
        .strip_prefix("loc:")
        .or_else(|| value.strip_prefix("LOC:"))
        .unwrap_or(value)
}

/// Reads the numeric prefix of a string, ignoring any trailing text.
fn leading_number(value: &str) -> Option<f64> {
    let value = value.trim_start();
    let end = value
        .char_indices()
        .find(|(_, c)| !matches!(c, '0'..='9' | '-' | '+' | '.' | 'e' | 'E'))
        .map(|(index, _)| index)
        .unwrap_or(value.len());

    value[..end].parse().ok()
}

fn validated(lat: f64, lon: f64) -> Option<MapLocation> {
    if lat.is_finite() && lon.is_finite() && lat.abs() <= 90.0 && lon.abs() <= 180.0 {
        Some(MapLocation { lat, lon })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f64 = 1e-9;

    fn assert_location(parsed: &ParsedMapText<'_>, lat: f64, lon: f64) {
        let location = parsed.location.as_ref().expect("a parsed location");

        assert!(
            (location.lat - lat).abs() < EPSILON,
            "latitude {}",
            location.lat
        );
        assert!(
            (location.lon - lon).abs() < EPSILON,
            "longitude {}",
            location.lon
        );
    }

    #[test]
    fn parses_yandex_whatshere_point() {
        let parsed = parse_map_text(
            "https://yandex.ru/maps/?whatshere[point]=44.562238,40.196004&whatshere[zoom]=17",
        );

        assert!(parsed.has_map_link);
        assert_location(&parsed, 40.196004, 44.562238);
    }

    #[test]
    fn parses_issue_example_yandex_link() {
        let parsed = parse_map_text(
            "https://yandex.com/maps/10262/yerevan/?ll=44.562400%2C40.195842&mode=whatshere&whatshere%5Bpoint%5D=44.562238%2C40.196004&whatshere%5Bzoom%5D=18.45239&z=19.8",
        );

        assert!(parsed.has_map_link);
        assert_location(&parsed, 40.196004, 44.562238);
    }

    #[test]
    fn parses_yandex_ll_as_lon_lat() {
        let parsed = parse_map_text("https://yandex.ru/maps/?ll=44.562238%2C40.196004&z=17");

        assert_location(&parsed, 40.196004, 44.562238);
    }

    #[test]
    fn parses_google_at_segment() {
        let parsed = parse_map_text("https://www.google.com/maps/@40.196004,44.562238,17z");

        assert_location(&parsed, 40.196004, 44.562238);
    }

    #[test]
    fn parses_google_query() {
        let parsed = parse_map_text("https://www.google.com/maps?q=40.196004,44.562238");

        assert_location(&parsed, 40.196004, 44.562238);
    }

    #[test]
    fn parses_google_data_markers() {
        let parsed = parse_map_text(
            "https://www.google.com/maps/place/Yerevan/data=!4m2!3d40.196004!4d44.562238",
        );

        assert_location(&parsed, 40.196004, 44.562238);
    }

    #[test]
    fn parses_google_loc_prefix_and_place_name() {
        let parsed =
            parse_map_text("https://www.google.com/maps?q=loc:40.196004,44.562238+(Yerevan)");

        assert_location(&parsed, 40.196004, 44.562238);
    }

    #[test]
    fn parses_osm_map_fragment() {
        let parsed = parse_map_text("https://www.openstreetmap.org/#map=17/40.196004/44.562238");

        assert_location(&parsed, 40.196004, 44.562238);
    }

    #[test]
    fn parses_osm_mlat_mlon() {
        let parsed = parse_map_text("https://www.openstreetmap.org/?mlat=40.196004&mlon=44.562238");

        assert_location(&parsed, 40.196004, 44.562238);
    }

    #[test]
    fn recognizes_short_link_without_location() {
        let parsed = parse_map_text("https://maps.app.goo.gl/abc123");

        assert!(parsed.has_map_link);
        assert!(parsed.location.is_none());
        assert!(parsed.description.is_empty());
    }

    #[test]
    fn rejects_out_of_range_coordinates() {
        let parsed = parse_map_text("https://www.google.com/maps?q=95.0,44.562238");

        assert!(parsed.has_map_link);
        assert!(parsed.location.is_none());
        assert!(parsed.description.is_empty());
    }

    #[test]
    fn keeps_words_around_the_link() {
        let parsed = parse_map_text(
            "A tree near the park https://www.google.com/maps/@40.196004,44.562238,17z please",
        );

        assert_eq!(parsed.description.as_ref(), "A tree near the park please");
        assert_location(&parsed, 40.196004, 44.562238);
    }

    #[test]
    fn trims_trailing_punctuation() {
        let parsed = parse_map_text("Look https://www.google.com/maps/@40.196004,44.562238,17z.");

        assert_eq!(parsed.description.as_ref(), "Look");
        assert_location(&parsed, 40.196004, 44.562238);
    }

    #[test]
    fn passes_through_text_without_a_link() {
        let text = "A tree near the park";
        let parsed = parse_map_text(text);

        assert!(!parsed.has_map_link);
        assert!(parsed.location.is_none());
        assert!(matches!(parsed.description, Cow::Borrowed(_)));
        assert_eq!(parsed.description.as_ref(), text);
    }

    #[test]
    fn parses_scheme_less_google_link() {
        let parsed = parse_map_text("www.google.com/maps/@40.196004,44.562238,17z");

        assert_location(&parsed, 40.196004, 44.562238);
    }
}
