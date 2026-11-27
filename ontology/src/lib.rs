#![allow(unexpected_cfgs)]
#![cfg_attr(all(doc, CHANNEL_NIGHTLY), feature(doc_cfg))]
#![doc = include_str!("../README.md")]
/*!
 * ## Feature flags
 */
#![cfg_attr(doc,doc = document_features::document_features!())]

use crate::utils::SourceRange;

//pub mod binser;
pub mod domain;
pub mod narrative;
pub mod terms;
pub mod utils;
pub(crate) mod __private {
    pub trait Sealed {}
}

pub trait Ftml: __private::Sealed {
    #[cfg(feature = "rdf")]
    fn triples(&self) -> impl IntoIterator<Item = ulo::rdf_types::Triple>;
    fn source_range(&self) -> SourceRange;
}

#[cfg(feature = "utoipa")]
#[test]
fn test_utoipa() {
    let mut v = Vec::new();
    <crate::narrative::documents::Document as utoipa::ToSchema>::schemas(&mut v);
    <crate::domain::modules::Module as utoipa::ToSchema>::schemas(&mut v);
    <crate::narrative::elements::Notation as utoipa::ToSchema>::schemas(&mut v);
}
