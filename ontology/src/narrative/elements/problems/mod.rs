mod feedback;
pub mod quizzes;
mod solutions;

use crate::{
    narrative::{
        DataRef, DocumentRange, Narrative,
        elements::{DocumentElement, DocumentElementRef, IsDocumentElement},
    },
    utils::SourceRange,
};
pub use feedback::*;
use ftml_uris::{DocumentElementUri, Id, SymbolUri};
//pub use quizzes::*;
pub use solutions::*;

#[derive(Clone, Debug)]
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
pub struct Problem {
    pub uri: DocumentElementUri,
    pub range: DocumentRange,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    #[cfg_attr(feature = "utoipa", schema(no_recursion))]
    pub children: Box<[DocumentElement]>,
    pub data: Box<ProblemData>,
}

#[derive(Clone, Debug)]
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
pub struct ProblemData {
    pub sub_problem: bool,
    pub autogradable: bool,
    pub points: Option<f32>,
    pub minutes: Option<f32>,
    #[cfg_attr(feature = "typescript", tsify(type = "DataRef"))]
    pub solutions: DataRef<Solutions>, //State::Seq<SolutionData>,
    #[cfg_attr(feature = "typescript", tsify(type = "DataRef[]"))]
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub gnotes: Box<[DataRef<GradingNote>]>,
    #[cfg_attr(feature = "typescript", tsify(type = "DataRef[]"))]
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    #[cfg_attr(feature = "utoipa", schema(value_type=Vec<DataRef<String>>))]
    pub hints: Box<[DataRef<Box<str>>]>,
    #[cfg_attr(feature = "typescript", tsify(type = "DataRef[]"))]
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    #[cfg_attr(feature = "utoipa", schema(value_type=Vec<DataRef<String>>))]
    pub notes: Box<[DataRef<Box<str>>]>,
    pub title: Option<Box<str>>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub styles: Box<[Id]>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub preconditions: Box<[(CognitiveDimension, SymbolUri)]>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub objectives: Box<[(CognitiveDimension, SymbolUri)]>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub source: SourceRange,
}

impl crate::__private::Sealed for Problem {}
impl crate::Ftml for Problem {
    #[cfg(feature = "rdf")]
    fn triples(&self) -> impl IntoIterator<Item = ulo::rdf_types::Triple> {
        use ftml_uris::FtmlUri;
        use ulo::triple;
        let iri = self.uri.to_iri();
        let iri2 = iri.clone();
        let iri3 = iri.clone();

        let base = self
            .contains_triples()
            .into_iter()
            .chain(self.data.objectives.iter().flat_map(move |(d, s)| {
                let b = ulo::rdf_types::BlankNode::default();
                [
                    triple!(<(iri2.clone())> ulo:has_objective (b.clone())!),
                    triple!((b.clone())! ulo:has_cognitive_dimension <(d.to_iri().into_owned())>),
                    triple!((b)! ulo:po_has_symbol <(s.to_iri())>),
                ]
            }))
            .chain(self.data.preconditions.iter().flat_map(move |(d, s)| {
                let b = ulo::rdf_types::BlankNode::default();
                [
                    triple!(<(iri3.clone())> ulo:has_precondition (b.clone())!),
                    triple!((b.clone())! ulo:has_cognitive_dimension <(d.to_iri().into_owned())>),
                    triple!((b)! ulo:po_has_symbol <(s.to_iri())>),
                ]
            }));
        // quick but ugly:
        let mut extra = Vec::new();
        if let Some(pts) = self.data.points {
            extra.push(triple!(<(iri.clone())> ulo:has_points !=(ulo::rdf_types::RDFTerm::Literal(
                ulo::rdf_types::Literal::new_typed_literal(pts.to_string(), ulo::xsd::DOUBLE.into_owned())
            ))));
        }
        if let Some(min) = self.data.minutes {
            extra.push(triple!(<(iri.clone())> ulo:has_minutes !=(ulo::rdf_types::RDFTerm::Literal(
                ulo::rdf_types::Literal::new_typed_literal(min.to_string(), ulo::xsd::DOUBLE.into_owned())
            ))));
        }

        base.chain(extra)
            .chain(std::iter::once(if self.data.sub_problem {
                triple!(<(iri)> : ulo:subproblem)
            } else {
                triple!(<(iri)> : ulo:problem)
            }))
    }
    #[inline]
    fn source_range(&self) -> crate::utils::SourceRange {
        self.data.source
    }
}
impl Narrative for Problem {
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
impl IsDocumentElement for Problem {
    #[inline]
    fn element_uri(&self) -> Option<&DocumentElementUri> {
        Some(&self.uri)
    }
    #[inline]
    fn as_ref(&self) -> DocumentElementRef<'_> {
        DocumentElementRef::Problem(self)
    }
    #[inline]
    fn from_element(e: DocumentElementRef<'_>) -> Option<&Self>
    where
        Self: Sized,
    {
        match e {
            DocumentElementRef::Problem(p) => Some(p),
            _ => None,
        }
    }
}

impl Eq for Problem {}
impl PartialEq for Problem {
    fn eq(&self, other: &Self) -> bool {
        self.data.sub_problem == other.data.sub_problem && self.uri == other.uri
    }
}
impl std::hash::Hash for Problem {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.data.sub_problem.hash(state);
        self.uri.hash(state);
    }
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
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
pub struct GradingNote {
    pub html: Box<str>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub answer_classes: Box<[AnswerClass]>,
}

#[derive(Debug, Clone)]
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
pub struct AnswerClass {
    pub id: Id,
    pub feedback: Box<str>,
    pub kind: AnswerKind,
    pub description: Box<str>,
}
impl Eq for AnswerClass {}
impl PartialEq for AnswerClass {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.id.eq(&other.id)
    }
}
impl std::hash::Hash for AnswerClass {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

#[derive(Debug, Clone)]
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
#[cfg_attr(
    any(feature = "serde", feature = "serde-lite"),
    serde(tag = "type", content = "value")
)]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
pub enum AnswerKind {
    Class(f32),
    Trait(f32),
}

#[derive(Debug, thiserror::Error)]
#[error("invalid value for answerclass kind")]
pub struct InvalidAnswerKind;

impl std::str::FromStr for AnswerKind {
    type Err = InvalidAnswerKind;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        #[allow(clippy::cast_precision_loss)]
        fn num(s: &str) -> Result<f32, InvalidAnswerKind> {
            if s.contains('.') {
                s.parse().map_err(|_| InvalidAnswerKind)
            } else {
                let i: Result<i32, InvalidAnswerKind> = s.parse().map_err(|_| InvalidAnswerKind);
                i.map(|i| i as _)
            }
        }
        let s = s.trim();
        s.strip_prefix('+').map_or_else(
            || {
                s.strip_prefix('-').map_or_else(
                    || num(s).map(AnswerKind::Class),
                    |s| num(s).map(|f| Self::Trait(-f)),
                )
            },
            |s| num(s).map(AnswerKind::Trait),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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
pub enum CognitiveDimension {
    Remember,
    Understand,
    Apply,
    Analyze,
    Evaluate,
    Create,
}
impl CognitiveDimension {
    #[cfg(feature = "rdf")]
    #[must_use]
    #[allow(clippy::enum_glob_use)]
    pub const fn to_iri(&self) -> ulo::rdf_types::NamedNodeRef<'static> {
        use CognitiveDimension::*;
        use ulo::ulo;
        match self {
            Remember => ulo::remember,
            Understand => ulo::understand,
            Apply => ulo::apply,
            Analyze => ulo::analyze,
            Evaluate => ulo::evaluate,
            Create => ulo::create,
        }
    }

    #[cfg(feature = "rdf")]
    #[must_use]
    pub fn from_iri(iri: ulo::rdf_types::NamedNodeRef) -> Option<Self> {
        Some(match iri {
            ulo::ulo::remember => Self::Remember,
            ulo::ulo::understand => Self::Understand,
            ulo::ulo::apply => Self::Apply,
            ulo::ulo::analyze => Self::Analyze,
            ulo::ulo::evaluate => Self::Evaluate,
            ulo::ulo::create => Self::Create,
            _ => return None,
        })
    }
}
impl std::fmt::Display for CognitiveDimension {
    #[allow(clippy::enum_glob_use)]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use CognitiveDimension::*;
        write!(
            f,
            "{}",
            match self {
                Remember => "remember",
                Understand => "understand",
                Apply => "apply",
                Analyze => "analyze",
                Evaluate => "evaluate",
                Create => "create",
            }
        )
    }
}

#[derive(Debug, thiserror::Error)]
#[error("string is not a cognitive dimension")]
pub struct NotACognitiveDimension;

impl std::str::FromStr for CognitiveDimension {
    type Err = NotACognitiveDimension;
    #[allow(clippy::enum_glob_use)]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        use CognitiveDimension::*;
        if s.eq_ignore_ascii_case("remember") {
            return Ok(Remember);
        }
        if s.eq_ignore_ascii_case("understand") {
            return Ok(Understand);
        }
        if s.eq_ignore_ascii_case("apply") {
            return Ok(Apply);
        }
        if s.eq_ignore_ascii_case("analyze") || s.eq_ignore_ascii_case("analyse") {
            return Ok(Analyze);
        }
        if s.eq_ignore_ascii_case("evaluate") {
            return Ok(Evaluate);
        }
        if s.eq_ignore_ascii_case("create") {
            return Ok(Create);
        }
        Err(NotACognitiveDimension)
    }
}

#[cfg(feature = "deepsize")]
impl deepsize::DeepSizeOf for ProblemData {
    fn deep_size_of_children(&self, _: &mut deepsize::Context) -> usize {
        (self.gnotes.len() * std::mem::size_of::<DataRef<GradingNote>>())
            + (self.hints.len() * std::mem::size_of::<DocumentRange>())
            + (self.notes.len() * std::mem::size_of::<DataRef<Box<str>>>())
            + (self.styles.len() * std::mem::size_of::<Id>())
            + (self.preconditions.len() * std::mem::size_of::<(CognitiveDimension, SymbolUri)>())
            + (self.objectives.len() * std::mem::size_of::<(CognitiveDimension, SymbolUri)>())
    }
}

#[cfg(feature = "deepsize")]
impl deepsize::DeepSizeOf for Problem {
    fn deep_size_of_children(&self, context: &mut deepsize::Context) -> usize {
        self.children
            .iter()
            .map(|v| std::mem::size_of_val(v) + v.deep_size_of_children(context))
            .sum::<usize>()
            + std::mem::size_of::<ProblemData>()
            + self.data.deep_size_of_children(context)
    }
}
