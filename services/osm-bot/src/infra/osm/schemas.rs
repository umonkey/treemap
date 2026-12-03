//! OSM API wire types and XML formatting.
//!
//! Ported from the application's `infra/osm/schemas.rs` so the bot can build the
//! same changesets and node bodies. The formatting helpers are pure and covered
//! by tests; the client only adds transport.

use crate::domain::get_osm_genus;
use crate::domain::get_osm_species;
use crate::domain::OsmTreeRecord;
use serde::Deserialize;
use std::collections::HashMap;
use std::fmt;
use xml::escape::escape_str_attribute;
use xml::reader::EventReader;
use xml::reader::XmlEvent;

pub const OSM_API_URL: &str = "https://api.openstreetmap.org/api/0.6";
pub const CHANGESET_HOST: &str = "https://yerevan.treemaps.app/";
pub const CHANGESET_SOURCE: &str = "survey";
pub const TREE_PAGE_URL: &str = "https://yerevan.treemaps.app/tree";

pub struct OsmChangeset {
    pub created_by: String,
    pub host: String,
    pub bot: bool,
    pub source: String,
    pub comment: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct OsmElement {
    #[serde(rename = "type")]
    pub element_type: String,
    pub id: u64,
    pub lat: f64,
    pub lon: f64,
    pub timestamp: String,
    pub version: u64,
    pub changeset: u64,
    pub user: String,
    pub uid: u64,
    pub tags: HashMap<String, String>,
}

impl OsmChangeset {
    fn to_xml(&self) -> String {
        let mut body = String::from("<changeset>");

        body.push_str(&osm_tag("created_by", &self.created_by));
        body.push_str(&osm_tag("host", &self.host));

        if self.bot {
            body.push_str(&osm_tag("bot", "yes"));
        }

        body.push_str(&osm_tag("source", &self.source));
        body.push_str(&osm_tag("comment", &self.comment));
        body.push_str("</changeset>");

        body
    }
}

impl fmt::Display for OsmChangeset {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "{}", self.to_xml())
    }
}

pub fn osm_tag(key: &str, value: &str) -> String {
    format!(
        r#"<tag k="{}" v="{}" />"#,
        escape_str_attribute(key),
        escape_str_attribute(value)
    )
}

/// Formats a tree measurement for OpenStreetMap. OSM defaults to metres,
/// so the unit must be omitted; the value must be a bare number.
pub fn format_size(value: f64) -> String {
    value.to_string()
}

/// Builds the body for creating a new tree node.
pub fn format_new_tree_node(changeset_id: u64, tree_id: u64, tree: &OsmTreeRecord) -> String {
    let mut xml = format!(
        "<node changeset=\"{}\" lat=\"{}\" lon=\"{}\">",
        changeset_id, tree.lat, tree.lon
    );

    xml.push_str(&osm_tag("natural", "tree"));

    if let Some(value) = get_osm_genus(&species_name(tree)) {
        xml.push_str(&osm_tag("genus", &value));
    }

    if let Some(value) = get_osm_species(&species_name(tree)) {
        xml.push_str(&osm_tag("species", &value));
    }

    if let Some(value) = tree.height {
        if value > 0.0 {
            xml.push_str(&osm_tag("height", &format_size(value)));
        }
    }

    if let Some(value) = tree.circumference {
        if value > 0.0 {
            xml.push_str(&osm_tag("circumference", &format_size(value)));
        }
    }

    if let Some(value) = tree.diameter_crown {
        if value > 0.0 {
            xml.push_str(&osm_tag("diameter_crown", &format_size(value)));
        }
    }

    let url = format!("{TREE_PAGE_URL}/{tree_id}");

    xml.push_str(&osm_tag("image", &url));
    xml.push_str("</node>");

    xml
}

/// Builds the body for updating an existing node, preserving all its tags.
pub fn format_node_update(changeset_id: u64, element: &OsmElement) -> String {
    let mut xml = format!(
        "<node changeset=\"{}\" id=\"{}\" version=\"{}\" lat=\"{}\" lon=\"{}\">",
        changeset_id, element.id, element.version, element.lat, element.lon
    );

    for (key, value) in &element.tags {
        xml.push_str(&osm_tag(key, value));
    }

    xml.push_str("</node>");

    xml
}

/// Builds an `osmChange` document that deletes the given `(id, version)` nodes.
pub fn format_delete_diff(changeset_id: u64, nodes: &[(u64, u64)]) -> String {
    let mut xml = String::from("<osmChange version=\"0.6\" generator=\"TreeMap\">\n");
    xml.push_str("  <delete>\n");

    for (id, version) in nodes {
        xml.push_str(&format!(
            "    <node id=\"{id}\" version=\"{version}\" changeset=\"{changeset_id}\" />\n"
        ));
    }

    xml.push_str("  </delete>\n");
    xml.push_str("</osmChange>");

    xml
}

/// Parses the `osm` document returned by a changeset download.
pub fn parse_osm_xml(xml: &str) -> anyhow::Result<Vec<OsmElement>> {
    let parser = EventReader::new(xml.as_bytes());
    let mut elements = Vec::new();
    let mut current: Option<OsmElement> = None;

    for event in parser {
        match event? {
            XmlEvent::StartElement {
                name, attributes, ..
            } => match name.local_name.as_str() {
                "node" => current = Some(node_from_attributes(&attributes)),
                "tag" => {
                    if let Some(element) = current.as_mut() {
                        let key = attribute(&attributes, "k");
                        let value = attribute(&attributes, "v");

                        if let (Some(key), Some(value)) = (key, value) {
                            element.tags.insert(key, value);
                        }
                    }
                }
                _ => {}
            },
            XmlEvent::EndElement { name } if name.local_name == "node" => {
                if let Some(element) = current.take() {
                    elements.push(element);
                }
            }
            _ => {}
        }
    }

    Ok(elements)
}

fn node_from_attributes(attributes: &[xml::attribute::OwnedAttribute]) -> OsmElement {
    OsmElement {
        element_type: "node".to_string(),
        id: attribute(attributes, "id")
            .and_then(|value| value.parse().ok())
            .unwrap_or_default(),
        lat: attribute(attributes, "lat")
            .and_then(|value| value.parse().ok())
            .unwrap_or_default(),
        lon: attribute(attributes, "lon")
            .and_then(|value| value.parse().ok())
            .unwrap_or_default(),
        timestamp: attribute(attributes, "timestamp").unwrap_or_default(),
        version: attribute(attributes, "version")
            .and_then(|value| value.parse().ok())
            .unwrap_or_default(),
        changeset: attribute(attributes, "changeset")
            .and_then(|value| value.parse().ok())
            .unwrap_or_default(),
        user: attribute(attributes, "user").unwrap_or_default(),
        uid: attribute(attributes, "uid")
            .and_then(|value| value.parse().ok())
            .unwrap_or_default(),
        tags: HashMap::new(),
    }
}

fn attribute(attributes: &[xml::attribute::OwnedAttribute], name: &str) -> Option<String> {
    attributes
        .iter()
        .find(|attribute| attribute.name.local_name == name)
        .map(|attribute| attribute.value.clone())
}

fn species_name(tree: &OsmTreeRecord) -> String {
    tree.species
        .clone()
        .or_else(|| tree.genus.clone())
        .unwrap_or_else(|| "Unknown".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record() -> OsmTreeRecord {
        OsmTreeRecord {
            id: 10,
            lat: 40.123456789,
            lon: 44.123456789,
            genus: None,
            species: Some("Platanus orientalis".to_string()),
            height: Some(6.5),
            circumference: Some(0.0),
            diameter_crown: None,
            ..Default::default()
        }
    }

    #[test]
    fn changeset_xml_keeps_the_attribution_tags() {
        let changeset = OsmChangeset {
            created_by: "osm-bot/0.1.0".to_string(),
            host: CHANGESET_HOST.to_string(),
            bot: true,
            source: CHANGESET_SOURCE.to_string(),
            comment: "Adding new trees.\n\n #treemapye".to_string(),
        };

        let xml = changeset.to_string();

        assert!(xml.contains(r#"<tag k="created_by" v="osm-bot/0.1.0" />"#));
        assert!(xml.contains(r#"<tag k="host" v="https://yerevan.treemaps.app/" />"#));
        assert!(xml.contains(r#"<tag k="bot" v="yes" />"#));
        assert!(xml.contains(r#"<tag k="source" v="survey" />"#));
        assert!(xml.contains("Adding new trees"));
    }

    #[test]
    fn new_node_xml_contains_the_tree_tags() {
        let xml = format_new_tree_node(5, 77, &record());

        assert!(xml.starts_with("<node changeset=\"5\" lat=\"40.123456789\" lon=\"44.123456789\">"));
        assert!(xml.contains(r#"<tag k="natural" v="tree" />"#));
        assert!(xml.contains(r#"<tag k="genus" v="Platanus" />"#));
        assert!(xml.contains(r#"<tag k="species" v="Platanus orientalis" />"#));
        assert!(xml.contains(r#"<tag k="height" v="6.5" />"#));
        assert!(!xml.contains("circumference"), "Zero values are skipped.");
        assert!(xml.contains(r#"<tag k="image" v="https://yerevan.treemaps.app/tree/77" />"#));
    }

    #[test]
    fn integer_sizes_are_written_without_a_unit() {
        let tree = OsmTreeRecord {
            height: Some(15.0),
            circumference: Some(2.0),
            diameter_crown: Some(7.0),
            ..record()
        };

        let xml = format_new_tree_node(5, 77, &tree);

        assert!(xml.contains(r#"<tag k="height" v="15" />"#));
        assert!(xml.contains(r#"<tag k="circumference" v="2" />"#));
        assert!(xml.contains(r#"<tag k="diameter_crown" v="7" />"#));
        assert!(!xml.contains("15m"));
        assert!(!xml.contains("2m"));
        assert!(!xml.contains("7m"));
    }

    #[test]
    fn fractional_sizes_keep_their_decimals() {
        let tree = OsmTreeRecord {
            circumference: Some(2.72),
            ..record()
        };

        let xml = format_new_tree_node(5, 77, &tree);

        assert!(xml.contains(r#"<tag k="circumference" v="2.72" />"#));
        assert!(!xml.contains("2.72m"));
    }

    #[test]
    fn node_update_xml_keeps_existing_tags() {
        let element = OsmElement {
            element_type: "node".to_string(),
            id: 10,
            lat: 40.0,
            lon: 44.0,
            timestamp: "2026-01-01T00:00:00Z".to_string(),
            version: 3,
            changeset: 5,
            user: "Mapper".to_string(),
            uid: 1,
            tags: HashMap::from([("natural".to_string(), "tree".to_string())]),
        };

        let xml = format_node_update(5, &element);

        assert!(xml.contains("id=\"10\" version=\"3\""));
        assert!(xml.contains(r#"<tag k="natural" v="tree" />"#));
    }

    #[test]
    fn delete_diff_xml_lists_versions() {
        let xml = format_delete_diff(9, &[(10, 3), (11, 4)]);

        assert!(xml.contains(r#"<node id="10" version="3" changeset="9" />"#));
        assert!(xml.contains(r#"<node id="11" version="4" changeset="9" />"#));
        assert!(xml.contains("<delete>"));
    }

    #[test]
    fn parses_the_changeset_download_document() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<osm version="0.6">
  <node id="10" lat="40.1" lon="44.1" version="2" changeset="7" timestamp="2026-01-01T00:00:00Z" user="Mapper" uid="1">
    <tag k="natural" v="tree" />
    <tag k="species" v="Platanus orientalis" />
  </node>
  <node id="11" lat="40.2" lon="44.2" version="1" changeset="7" timestamp="2026-01-01T00:00:00Z" user="Mapper" uid="1" />
</osm>"#;

        let elements = parse_osm_xml(xml).expect("Parse failed.");

        assert_eq!(elements.len(), 2);
        assert_eq!(elements[0].id, 10);
        assert_eq!(elements[0].version, 2);
        assert_eq!(
            elements[0].tags.get("species").map(String::as_str),
            Some("Platanus orientalis")
        );
        assert!(elements[1].tags.is_empty());
    }
}
