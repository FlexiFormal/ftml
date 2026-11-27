use ftml_uris::DocumentElementUri;

use crate::{
    narrative::{
        DocumentRange, Narrative,
        elements::{DocumentElement, DocumentElementRef, IsDocumentElement},
    },
    utils::SourceRange,
};

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize, bincode::Decode, bincode::Encode)
)]
#[cfg_attr(
    feature = "serde-lite",
    derive(serde_lite::Serialize, serde_lite::Deserialize)
)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
pub struct Section {
    pub range: DocumentRange,
    pub uri: DocumentElementUri,
    //pub level: SectionLevel,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub title: Option<Box<str>>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    #[cfg_attr(feature = "utoipa", schema(no_recursion))]
    pub children: Box<[DocumentElement]>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub source: SourceRange,
}
impl crate::__private::Sealed for Section {}
impl crate::Ftml for Section {
    #[cfg(feature = "rdf")]
    fn triples(&self) -> impl IntoIterator<Item = ulo::rdf_types::Triple> {
        use ftml_uris::FtmlUri;
        use ulo::triple;
        let iri = self.uri.to_iri();
        self.contains_triples()
            .into_iter()
            .chain(std::iter::once(triple!(<(iri)> : ulo:section)))
    }
    #[inline]
    fn source_range(&self) -> SourceRange {
        self.source
    }
}
impl Narrative for Section {
    #[inline]
    fn narrative_uri(&self) -> Option<ftml_uris::NarrativeUriRef<'_>> {
        Some(ftml_uris::NarrativeUriRef::Element(&self.uri))
    }
    #[inline]
    fn children(
        &self,
    ) -> impl ExactSizeIterator<Item = DocumentElementRef<'_>> + DoubleEndedIterator {
        self.children.iter().map(DocumentElement::as_ref)
    }
}
impl IsDocumentElement for Section {
    #[inline]
    fn element_uri(&self) -> Option<&DocumentElementUri> {
        Some(&self.uri)
    }
    #[inline]
    fn as_ref(&self) -> DocumentElementRef<'_> {
        DocumentElementRef::Section(self)
    }
    #[inline]
    fn from_element(e: DocumentElementRef<'_>) -> Option<&Self>
    where
        Self: Sized,
    {
        match e {
            DocumentElementRef::Section(p) => Some(p),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize, bincode::Decode, bincode::Encode)
)]
#[cfg_attr(
    feature = "serde-lite",
    derive(serde_lite::Serialize, serde_lite::Deserialize)
)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
pub struct Slide {
    pub range: DocumentRange,
    pub uri: DocumentElementUri,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub title: Option<Box<str>>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    #[cfg_attr(feature = "utoipa", schema(no_recursion))]
    pub children: Box<[DocumentElement]>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub source: SourceRange,
}
impl crate::__private::Sealed for Slide {}
impl crate::Ftml for Slide {
    #[cfg(feature = "rdf")]
    fn triples(&self) -> impl IntoIterator<Item = ulo::rdf_types::Triple> {
        use ftml_uris::FtmlUri;
        use ulo::triple;
        let iri = self.uri.to_iri();
        self.contains_triples()
            .into_iter()
            .chain(std::iter::once(triple!(<(iri)> : ulo:slide)))
    }
    #[inline]
    fn source_range(&self) -> SourceRange {
        self.source
    }
}
impl Narrative for Slide {
    #[inline]
    fn narrative_uri(&self) -> Option<ftml_uris::NarrativeUriRef<'_>> {
        Some(ftml_uris::NarrativeUriRef::Element(&self.uri))
    }
    #[inline]
    fn children(
        &self,
    ) -> impl ExactSizeIterator<Item = DocumentElementRef<'_>> + DoubleEndedIterator {
        self.children.iter().map(DocumentElement::as_ref)
    }
}
impl IsDocumentElement for Slide {
    #[inline]
    fn element_uri(&self) -> Option<&DocumentElementUri> {
        Some(&self.uri)
    }
    #[inline]
    fn as_ref(&self) -> DocumentElementRef<'_> {
        DocumentElementRef::Slide(self)
    }
    #[inline]
    fn from_element(e: DocumentElementRef<'_>) -> Option<&Self>
    where
        Self: Sized,
    {
        match e {
            DocumentElementRef::Slide(p) => Some(p),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize, bincode::Decode, bincode::Encode)
)]
#[cfg_attr(
    feature = "serde-lite",
    derive(serde_lite::Serialize, serde_lite::Deserialize)
)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(tag = "type"))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
#[repr(u8)]
pub enum SectionLevel {
    #[default]
    Part = 0,
    Chapter = 1,
    Section = 2,
    Subsection = 3,
    Subsubsection = 4,
    Paragraph = 5,
    Subparagraph = 6,
}
#[cfg(feature = "typescript")]
impl ftml_js_utils::conversion::ToJs for SectionLevel {
    type Error = std::convert::Infallible;
    fn to_js(&self) -> Result<wasm_bindgen::JsValue, Self::Error> {
        Ok(wasm_bindgen::JsValue::from_f64((*self as u8).into()))
    }
}

#[cfg(feature = "typescript")]
#[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
impl wasm_bindgen::convert::TryFromJsValue for SectionLevel {
    fn try_from_js_value(value: wasm_bindgen::JsValue) -> Result<Self, wasm_bindgen::JsValue> {
        let Some(jbyte) = value.as_f64() else {
            return Err(value);
        };
        let u = jbyte as u8;
        Ok(match u {
            0 => Self::Part,
            1 => Self::Chapter,
            2 => Self::Section,
            3 => Self::Subsection,
            4 => Self::Subsubsection,
            5 => Self::Paragraph,
            6 => Self::Subparagraph,
            _ => return Err(value),
        })
    }
    fn try_from_js_value_ref(value: &wasm_bindgen::JsValue) -> Option<Self> {
        let u = value.as_f64()? as u8;
        Some(match u {
            0 => Self::Part,
            1 => Self::Chapter,
            2 => Self::Section,
            3 => Self::Subsection,
            4 => Self::Subsubsection,
            5 => Self::Paragraph,
            6 => Self::Subparagraph,
            _ => return None,
        })
    }
}

impl Ord for SectionLevel {
    #[inline]
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let su: u8 = (*self).into();
        let ou: u8 = (*other).into();
        ou.cmp(&su)
    }
}
impl PartialOrd for SectionLevel {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl SectionLevel {
    #[must_use]
    pub const fn inc(self) -> Self {
        match self {
            Self::Part => Self::Chapter,
            Self::Chapter => Self::Section,
            Self::Section => Self::Subsection,
            Self::Subsection => Self::Subsubsection,
            Self::Subsubsection => Self::Paragraph,
            _ => Self::Subparagraph,
        }
    }
}
impl std::fmt::Display for SectionLevel {
    #[allow(clippy::enum_glob_use)]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use SectionLevel::*;
        write!(
            f,
            "{}",
            match self {
                Part => "Part",
                Chapter => "Chapter",
                Section => "Section",
                Subsection => "Subsection",
                Subsubsection => "Subsubsection",
                Paragraph => "Paragraph",
                Subparagraph => "Subparagraph",
            }
        )
    }
}

#[derive(thiserror::Error, Debug)]
#[error("invalid section level")]
pub struct InvalidSectionLevel;

impl TryFrom<u8> for SectionLevel {
    type Error = InvalidSectionLevel;
    #[allow(clippy::enum_glob_use)]
    fn try_from(value: u8) -> Result<Self, InvalidSectionLevel> {
        use SectionLevel::*;
        match value {
            0 => Ok(Part),
            1 => Ok(Chapter),
            2 => Ok(Section),
            3 => Ok(Subsection),
            4 => Ok(Subsubsection),
            5 => Ok(Paragraph),
            6 => Ok(Subparagraph),
            _ => Err(InvalidSectionLevel),
        }
    }
}
impl From<SectionLevel> for u8 {
    #[inline]
    fn from(s: SectionLevel) -> Self {
        s as _
    }
}

#[cfg(feature = "deepsize")]
impl deepsize::DeepSizeOf for Section {
    fn deep_size_of_children(&self, context: &mut deepsize::Context) -> usize {
        self.title.as_ref().map(|t| t.len()).unwrap_or_default()
            + self
                .children
                .iter()
                .map(|e| std::mem::size_of_val(e) + e.deep_size_of_children(context))
                .sum::<usize>()
    }
}

#[cfg(feature = "deepsize")]
impl deepsize::DeepSizeOf for Slide {
    fn deep_size_of_children(&self, context: &mut deepsize::Context) -> usize {
        self.title.as_ref().map(|t| t.len()).unwrap_or_default()
            + self
                .children
                .iter()
                .map(|e| std::mem::size_of_val(e) + e.deep_size_of_children(context))
                .sum::<usize>()
    }
}
