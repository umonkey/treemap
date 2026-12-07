//! This module contains the code split by the business domain.
//! Each included module has its own actions, responders and domain code.

#[allow(dead_code)]
pub mod alert;
pub mod alert_file;
pub mod alert_photo;
pub mod api_token;
pub mod batch;
pub mod comment;
pub mod cost;
pub mod email;
pub mod export;
pub mod file;
pub mod health;
pub mod heatmap;
pub mod iam;
pub mod instance;
pub mod journal;
pub mod like;
pub mod login;
pub mod mcp_token;
pub mod observation;
pub mod panorama;
pub mod photo;
pub mod recording;
pub mod settings;
pub mod species;
pub mod stats;
pub mod storage;
pub mod street;
pub mod tag;
#[allow(dead_code)]
pub mod tree;
pub mod tree_file;
#[allow(dead_code)]
pub mod upload;
pub mod user;
pub mod water;
pub mod water_file;
