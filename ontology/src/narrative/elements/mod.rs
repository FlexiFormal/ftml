pub mod notations;
pub mod paragraphs;
pub mod problems;
pub mod sections;
pub mod variables;

use crate::{
    Ftml,
    narrative::{
        DocumentRange,
        elements::notations::{NotationReference, VariableNotationReference},
    },
    terms::{Term, TermContainer},
    utils::SourceRange,
};
use ftml_uris::{DocumentElementUri, DocumentUri, Id, ModuleUri, SymbolUri};
pub use notations::Notation;
pub use paragraphs::LogicalParagraph;
pub use problems::Problem;
pub use sections::{Section, SectionLevel, Slide};
pub use variables::VariableDeclaration;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde-lite",
    derive(serde_lite::Serialize, serde_lite::Deserialize)
)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(tag = "type"))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
pub enum ParagraphOrProblemKind {
    #[cfg_attr(feature = "utoipa", schema(title = "Definition"))]
    Definition,
    #[cfg_attr(feature = "utoipa", schema(title = "Example"))]
    Example,
    #[cfg_attr(feature = "utoipa", schema(title = "Problem"))]
    Problem(problems::CognitiveDimension),
    #[cfg_attr(feature = "utoipa", schema(title = "SubProblem"))]
    SubProblem(problems::CognitiveDimension),
}

#[derive(Debug, Clone)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde-lite",
    derive(serde_lite::Serialize, serde_lite::Deserialize)
)]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(tag = "type"))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
pub enum SlideElement {
    #[cfg_attr(feature = "utoipa", schema(title = "Slide"))]
    Slide {
        html: Box<str>,
        uri: DocumentElementUri,
    },
    #[cfg_attr(feature = "utoipa", schema(title = "Paragraph"))]
    Paragraph {
        html: Box<str>,
        uri: DocumentElementUri,
    },
    #[cfg_attr(feature = "utoipa", schema(title = "inputref"))]
    Inputref { uri: DocumentUri },
    #[cfg_attr(feature = "utoipa", schema(title = "Section"))]
    Section {
        uri: DocumentElementUri,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        title: Option<Box<str>>,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        #[cfg_attr(feature = "typescript", tsify(type = "SlideElement[]"))]
        #[cfg_attr(feature = "utoipa", schema(no_recursion))]
        children: Vec<Self>,
    },
}

pub trait IsDocumentElement: super::Narrative {
    fn as_ref(&self) -> DocumentElementRef<'_>;
    fn from_element(e: DocumentElementRef<'_>) -> Option<&Self>
    where
        Self: Sized;

    fn element_uri(&self) -> Option<&DocumentElementUri>;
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
pub enum DocumentElement {
    //SetSectionLevel(SectionLevel),
    UseModule {
        uri: ModuleUri,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        source: SourceRange,
    },
    Module {
        range: DocumentRange,
        module: ModuleUri,
        #[cfg_attr(feature = "typescript", tsify(type = "DocumentElement[]"))]
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        #[cfg_attr(feature = "utoipa", schema(no_recursion))]
        children: Box<[Self]>,
    },
    MathStructure {
        range: DocumentRange,
        structure: SymbolUri,
        #[cfg_attr(feature = "typescript", tsify(type = "DocumentElement[]"))]
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        #[cfg_attr(feature = "utoipa", schema(no_recursion))]
        children: Box<[Self]>,
    },
    Extension {
        range: DocumentRange,
        extension: SymbolUri,
        target: SymbolUri,
        #[cfg_attr(feature = "typescript", tsify(type = "DocumentElement[]"))]
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        #[cfg_attr(feature = "utoipa", schema(no_recursion))]
        children: Box<[Self]>,
    },
    Morphism {
        range: DocumentRange,
        morphism: SymbolUri,
        #[cfg_attr(feature = "typescript", tsify(type = "DocumentElement[]"))]
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        #[cfg_attr(feature = "utoipa", schema(no_recursion))]
        children: Box<[Self]>,
    },
    SymbolDeclaration(SymbolUri),
    ImportModule(ModuleUri),
    Section(Section),
    #[cfg_attr(feature = "utoipa", schema(no_recursion))]
    SkipSection(
        #[cfg_attr(feature = "typescript", tsify(type = "DocumentElement[]"))]
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        Box<[Self]>,
    ),
    Paragraph(LogicalParagraph),
    Problem(Problem),
    Slide(Slide),
    DocumentReference {
        uri: DocumentElementUri,
        target: DocumentUri,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        source: SourceRange,
    },
    Notation(NotationReference),
    VariableDeclaration(VariableDeclaration),
    VariableNotation(VariableNotationReference),
    Definiendum {
        range: DocumentRange,
        uri: SymbolUri,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        source: SourceRange,
    },
    SymbolReference {
        range: DocumentRange,
        uri: SymbolUri,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        notation: Option<Id>,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        source: SourceRange,
    },
    VariableReference {
        range: DocumentRange,
        uri: DocumentElementUri,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        notation: Option<Id>,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        source: SourceRange,
    },
    Term(DocumentTerm),
}
impl crate::__private::Sealed for DocumentElement {}

#[allow(clippy::unsafe_derive_deserialize)]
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
#[non_exhaustive]
pub struct DocumentTerm {
    pub uri: DocumentElementUri,
    pub term: TermContainer,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    inferred_type: crate::terms::MutableTerm,
}
impl PartialEq for DocumentTerm {
    fn eq(&self, other: &Self) -> bool {
        self.uri == other.uri && self.term == other.term
    }
}
impl std::hash::Hash for DocumentTerm {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.uri.hash(state);
    }
}
impl Eq for DocumentTerm {}
impl crate::__private::Sealed for DocumentTerm {}
impl DocumentTerm {
    #[must_use]
    pub fn new(uri: DocumentElementUri, t: Term, range: Option<SourceRange>) -> Self {
        Self {
            uri,
            term: TermContainer::new(t, range),
            inferred_type: crate::terms::MutableTerm::default(),
        }
    }
    #[must_use]
    pub fn get_type(&self) -> Option<Term> {
        self.inferred_type.0.lock().clone()
    }
    pub fn set_type(&self, tp: Term) {
        *self.inferred_type.0.lock() = Some(tp);
    }
    #[must_use]
    pub const fn get_parsed(&self) -> &Term {
        // SAFETY: by construction, self.term should never be empty
        unsafe { self.term.get_parsed().unwrap_unchecked() }
    }
    #[must_use]
    pub fn presentation(&self) -> Term {
        // SAFETY: by construction, self.term should never be empty
        unsafe { self.term.presentation().unwrap_unchecked() }
    }
}
impl crate::Ftml for DocumentTerm {
    #[cfg(feature = "rdf")]
    fn triples(&self) -> impl IntoIterator<Item = ulo::rdf_types::Triple> {
        use crate::terms::IsTerm;
        use ftml_uris::FtmlUri;
        use ulo::triple;
        macro_rules! syms {
            ($iri:ident $e:expr) => {{
                $e.symbols().collect::<rustc_hash::FxHashSet<_>>().into_iter()
                    .map(move |s| triple!(<($iri.clone())> ulo:crossrefs <(s.to_iri())>))
            }};
        }
        let iri = self.uri.to_iri();
        let iri2 = iri.clone();
        let term = self.get_parsed();
        syms!(iri term).chain(std::iter::once(triple!(<(iri2)>: ulo:term)))
    }
    #[inline]
    fn source_range(&self) -> SourceRange {
        self.term.source
    }
}
impl IsDocumentElement for DocumentTerm {
    #[inline]
    fn as_ref(&self) -> DocumentElementRef<'_> {
        DocumentElementRef::Term(self)
    }
    fn from_element(e: DocumentElementRef<'_>) -> Option<&Self>
    where
        Self: Sized,
    {
        if let DocumentElementRef::Term(t) = e {
            Some(t)
        } else {
            None
        }
    }
    #[inline]
    fn element_uri(&self) -> Option<&DocumentElementUri> {
        Some(&self.uri)
    }
}

impl super::Narrative for DocumentTerm {
    #[inline]
    fn narrative_uri(&self) -> Option<ftml_uris::NarrativeUriRef<'_>> {
        Some(ftml_uris::NarrativeUriRef::Element(&self.uri))
    }
    fn children(
        &self,
    ) -> impl ExactSizeIterator<Item = DocumentElementRef<'_>> + DoubleEndedIterator {
        std::iter::empty()
    }
}

impl super::Narrative for DocumentElement {
    #[inline]
    fn narrative_uri(&self) -> Option<ftml_uris::NarrativeUriRef<'_>> {
        self.element_uri().map(ftml_uris::NarrativeUriRef::Element)
    }
    fn children(
        &self,
    ) -> impl ExactSizeIterator<Item = DocumentElementRef<'_>> + DoubleEndedIterator {
        #[allow(clippy::enum_glob_use)]
        use either_of::EitherOf6::*;
        match self {
            //Self::SetSectionLevel(_) |
            Self::UseModule { .. }
            | Self::SymbolDeclaration(_)
            | Self::ImportModule { .. }
            | Self::VariableDeclaration(_)
            | Self::DocumentReference { .. }
            | Self::Definiendum { .. }
            | Self::SymbolReference { .. }
            | Self::VariableReference { .. }
            | Self::Notation { .. }
            | Self::VariableNotation { .. }
            | Self::Term { .. } => A(std::iter::empty()),
            Self::Module { children, .. }
            | Self::MathStructure { children, .. }
            | Self::Extension { children, .. }
            | Self::Morphism { children, .. }
            | Self::SkipSection(children) => B(children.iter().map(Self::as_ref)),
            Self::Section(s) => C(s.children()),
            Self::Slide(s) => D(s.children()),
            Self::Paragraph(s) => E(s.children()),
            Self::Problem(s) => F(s.children()),
        }
    }
}
impl Ftml for DocumentElement {
    #[cfg(feature = "rdf")]
    fn triples(&self) -> impl IntoIterator<Item = ulo::rdf_types::Triple> {
        match self {
            //Self::SetSectionLevel(_) |
            Self::UseModule { .. }
            | Self::SymbolDeclaration(_)
            | Self::ImportModule { .. }
            | Self::DocumentReference { .. }
            | Self::Definiendum { .. }
            | Self::SymbolReference { .. }
            | Self::VariableReference { .. } => RdfIterator::Empty(self.as_ref()),
            Self::Module { children, .. }
            | Self::MathStructure { children, .. }
            | Self::Extension { children, .. }
            | Self::Morphism { children, .. }
            | Self::SkipSection(children) => {
                RdfIterator::Children(Box::new(children.iter().flat_map(Ftml::triples)))
            }
            Self::Section(s) => RdfIterator::Section(s.triples().into_iter()),
            Self::Slide(s) => RdfIterator::Slide(s.triples().into_iter()),
            Self::Paragraph(s) => RdfIterator::Paragraph(s.triples().into_iter()),
            Self::Problem(s) => RdfIterator::Problem(s.triples().into_iter()),
            Self::VariableDeclaration(v) => RdfIterator::Var(v.triples().into_iter()),
            Self::Notation(n) => RdfIterator::Notation(n.triples().into_iter()),
            Self::VariableNotation(n) => RdfIterator::VarNotation(n.triples().into_iter()),
            Self::Term(t) => RdfIterator::Term(t.triples().into_iter()),
        }
    }

    fn source_range(&self) -> SourceRange {
        match self {
            //Self::SetSectionLevel(_) |
            Self::UseModule { source, .. }
            | Self::DocumentReference { source, .. }
            | Self::Definiendum { source, .. }
            | Self::SymbolReference { source, .. }
            | Self::VariableReference { source, .. } => *source,
            Self::Term(t) => t.source_range(),
            Self::Module { .. }
            | Self::MathStructure { .. }
            | Self::Extension { .. }
            | Self::Morphism { .. }
            | Self::SymbolDeclaration(_)
            | Self::ImportModule(_)
            | Self::SkipSection(_) => SourceRange::DEFAULT,
            Self::VariableDeclaration(e) => e.source_range(),
            Self::Notation(e) => e.source_range(),
            Self::VariableNotation(e) => e.source_range(),
            Self::Section(e) => e.source_range(),
            Self::Slide(e) => e.source_range(),
            Self::Paragraph(e) => e.source_range(),
            Self::Problem(e) => e.source_range(),
        }
    }
}
impl DocumentElement {
    #[must_use]
    pub fn children_lt(&self) -> Option<&[Self]> {
        match self {
            //Self::SetSectionLevel(_) |
            Self::UseModule { .. }
            | Self::SymbolDeclaration(_)
            | Self::ImportModule(_)
            | Self::VariableDeclaration(_)
            | Self::DocumentReference { .. }
            | Self::Definiendum { .. }
            | Self::SymbolReference { .. }
            | Self::VariableReference { .. }
            | Self::Notation { .. }
            | Self::VariableNotation { .. }
            | Self::Term { .. } => None,
            Self::Module { children, .. }
            | Self::MathStructure { children, .. }
            | Self::Extension { children, .. }
            | Self::Morphism { children, .. }
            | Self::SkipSection(children) => Some(&**children),
            Self::Section(s) => Some(&*s.children),
            Self::Slide(s) => Some(&*s.children),
            Self::Paragraph(s) => Some(&*s.children),
            Self::Problem(s) => Some(&*s.children),
        }
    }
}

#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde-lite", derive(serde_lite::Serialize))]
pub enum DocumentElementRef<'d> {
    //SetSectionLevel(SectionLevel),
    UseModule {
        uri: &'d ModuleUri,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        source: SourceRange,
    },
    Module {
        range: DocumentRange,
        module: &'d ModuleUri,
        children: &'d [DocumentElement],
    },
    MathStructure {
        range: DocumentRange,
        structure: &'d SymbolUri,
        children: &'d [DocumentElement],
    },
    Extension {
        range: DocumentRange,
        extension: &'d SymbolUri,
        target: &'d SymbolUri,
        children: &'d [DocumentElement],
    },
    Morphism {
        range: DocumentRange,
        morphism: &'d SymbolUri,
        children: &'d [DocumentElement],
    },
    SymbolDeclaration(&'d SymbolUri),
    ImportModule(&'d ModuleUri),

    Section(&'d Section),
    SkipSection(&'d [DocumentElement]),
    Paragraph(&'d LogicalParagraph),
    Problem(&'d Problem),
    Slide(&'d Slide),
    DocumentReference {
        uri: &'d DocumentElementUri,
        target: &'d DocumentUri,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        source: SourceRange,
    },
    Notation(&'d NotationReference),
    VariableDeclaration(&'d VariableDeclaration),
    VariableNotation(&'d VariableNotationReference),
    Definiendum {
        range: DocumentRange,
        uri: &'d SymbolUri,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        source: SourceRange,
    },
    SymbolReference {
        range: DocumentRange,
        uri: &'d SymbolUri,
        notation: Option<&'d Id>,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        source: SourceRange,
    },
    VariableReference {
        range: DocumentRange,
        uri: &'d DocumentElementUri,
        notation: Option<&'d Id>,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        source: SourceRange,
    },
    Term(&'d DocumentTerm),
}

impl<'r> DocumentElementRef<'r> {
    pub fn children_lt(
        self,
    ) -> impl ExactSizeIterator<Item = DocumentElementRef<'r>> + DoubleEndedIterator {
        use super::Narrative;
        #[allow(clippy::enum_glob_use)]
        use either_of::EitherOf6::*;
        match self {
            //Self::SetSectionLevel(_) |
            Self::UseModule { .. }
            | Self::SymbolDeclaration(_)
            | Self::ImportModule(_)
            | Self::VariableDeclaration(_)
            | Self::DocumentReference { .. }
            | Self::Definiendum { .. }
            | Self::SymbolReference { .. }
            | Self::VariableReference { .. }
            | Self::Notation { .. }
            | Self::VariableNotation { .. }
            | Self::Term { .. } => A(std::iter::empty()),
            Self::Module { children, .. }
            | Self::MathStructure { children, .. }
            | Self::Extension { children, .. }
            | Self::Morphism { children, .. }
            | Self::SkipSection(children) => B(children.iter().map(DocumentElement::as_ref)),
            Self::Section(s) => C(s.children()),
            Self::Slide(s) => D(s.children()),
            Self::Paragraph(s) => E(s.children()),
            Self::Problem(s) => F(s.children()),
        }
    }
}

impl crate::__private::Sealed for DocumentElementRef<'_> {}
impl super::Narrative for DocumentElementRef<'_> {
    #[inline]
    fn narrative_uri(&self) -> Option<ftml_uris::NarrativeUriRef<'_>> {
        self.element_uri().map(ftml_uris::NarrativeUriRef::Element)
    }
    #[inline]
    fn children(
        &self,
    ) -> impl ExactSizeIterator<Item = DocumentElementRef<'_>> + DoubleEndedIterator {
        self.children_lt()
    }
}
impl crate::Ftml for DocumentElementRef<'_> {
    #[cfg(feature = "rdf")]
    fn triples(&self) -> impl IntoIterator<Item = ulo::rdf_types::Triple> {
        match self {
            //Self::SetSectionLevel(_)
            Self::UseModule { .. }
            | Self::SymbolDeclaration(_)
            | Self::ImportModule(_)
            | Self::DocumentReference { .. }
            | Self::Definiendum { .. }
            | Self::SymbolReference { .. }
            | Self::VariableReference { .. } => RdfIterator::Empty(*self),
            Self::Module { children, .. }
            | Self::MathStructure { children, .. }
            | Self::Extension { children, .. }
            | Self::Morphism { children, .. }
            | Self::SkipSection(children) => {
                RdfIterator::Children(Box::new(children.iter().flat_map(Ftml::triples)))
            }
            Self::Section(s) => RdfIterator::Section(s.triples().into_iter()),
            Self::Slide(s) => RdfIterator::Slide(s.triples().into_iter()),
            Self::Paragraph(s) => RdfIterator::Paragraph(s.triples().into_iter()),
            Self::Problem(s) => RdfIterator::Problem(s.triples().into_iter()),
            Self::VariableDeclaration(v) => RdfIterator::Var(v.triples().into_iter()),
            Self::Notation(n) => RdfIterator::Notation(n.triples().into_iter()),
            Self::VariableNotation(n) => RdfIterator::VarNotation(n.triples().into_iter()),
            Self::Term(t) => RdfIterator::Term(t.triples().into_iter()),
        }
    }

    fn source_range(&self) -> SourceRange {
        match self {
            //Self::SetSectionLevel(_) |
            Self::UseModule { source, .. }
            | Self::DocumentReference { source, .. }
            | Self::Definiendum { source, .. }
            | Self::SymbolReference { source, .. }
            | Self::VariableReference { source, .. } => *source,
            Self::Term(t) => t.source_range(),
            Self::Module { .. }
            | Self::MathStructure { .. }
            | Self::Extension { .. }
            | Self::Morphism { .. }
            | Self::SymbolDeclaration(_)
            | Self::ImportModule(_)
            | Self::SkipSection(_) => SourceRange::DEFAULT,
            Self::VariableDeclaration(e) => e.source_range(),
            Self::Notation(e) => e.source_range(),
            Self::VariableNotation(e) => e.source_range(),
            Self::Section(e) => e.source_range(),
            Self::Slide(e) => e.source_range(),
            Self::Paragraph(e) => e.source_range(),
            Self::Problem(e) => e.source_range(),
        }
    }
}

pub trait FlatIterable {
    type Ref: std::ops::Deref<Target = DocumentElement>;
    fn flat(self) -> impl Iterator<Item = Self::Ref>;
}

impl<'a, I: Iterator<Item = &'a DocumentElement>> FlatIterable for I {
    type Ref = &'a DocumentElement;
    fn flat(self) -> impl Iterator<Item = Self::Ref> {
        self.flat_map(|e| {
            if e.flat_children().is_empty() {
                either::Right(std::iter::once(e))
            } else {
                either::Left(e.flat_children().iter())
            }
        })
    }
}

impl DocumentElement {
    #[must_use]
    pub fn flat_children(&self) -> &[Self] {
        match self {
            //Self::SetSectionLevel(_) |
            Self::UseModule { .. }
            | Self::SymbolDeclaration(_)
            | Self::ImportModule(_)
            | Self::Definiendum { .. }
            | Self::SymbolReference { .. }
            | Self::VariableReference { .. }
            | Self::Section(_)
            | Self::Paragraph(_)
            | Self::Problem(_)
            | Self::VariableDeclaration(_)
            | Self::Slide { .. }
            | Self::DocumentReference { .. }
            | Self::Notation { .. }
            | Self::VariableNotation { .. }
            | Self::Term { .. } => &[],
            Self::Module { children, .. }
            | Self::MathStructure { children, .. }
            | Self::Extension { children, .. }
            | Self::Morphism { children, .. }
            | Self::SkipSection(children) => children,
        }
    }
    #[must_use]
    pub const fn element_uri(&self) -> Option<&DocumentElementUri> {
        Some(match self {
            // Self::SetSectionLevel(_) |
            Self::UseModule { .. }
            | Self::Module { .. }
            | Self::MathStructure { .. }
            | Self::Extension { .. }
            | Self::Morphism { .. }
            | Self::SymbolDeclaration(_)
            | Self::ImportModule(_)
            | Self::SkipSection(_)
            | Self::Definiendum { .. }
            | Self::SymbolReference { .. }
            | Self::VariableReference { .. } => return None,
            Self::Section(s) => &s.uri,
            Self::Paragraph(s) => &s.uri,
            Self::Problem(s) => &s.uri,
            Self::VariableDeclaration(s) => &s.uri,
            Self::Slide(s) => &s.uri,
            Self::DocumentReference { uri, .. }
            | Self::Notation(NotationReference { uri, .. })
            | Self::VariableNotation(VariableNotationReference { uri, .. })
            | Self::Term(DocumentTerm { uri, .. }) => uri,
        })
    }
    #[allow(clippy::too_many_lines)]
    #[must_use]
    pub fn as_ref(&self) -> DocumentElementRef<'_> {
        match self {
            //Self::SetSectionLevel(l) => DocumentElementRef::SetSectionLevel(*l),
            Self::UseModule { uri, source } => DocumentElementRef::UseModule {
                uri,
                source: *source,
            },
            Self::Module {
                range,
                module,
                children,
            } => DocumentElementRef::Module {
                range: *range,
                module,
                children,
            },
            Self::MathStructure {
                range,
                structure,
                children,
            } => DocumentElementRef::MathStructure {
                range: *range,
                structure,
                children,
            },
            Self::Extension {
                range,
                extension,
                target,
                children,
            } => DocumentElementRef::Extension {
                range: *range,
                extension,
                target,
                children,
            },
            Self::Morphism {
                range,
                morphism,
                children,
            } => DocumentElementRef::Morphism {
                range: *range,
                morphism,
                children,
            },
            Self::SymbolDeclaration(uri) => DocumentElementRef::SymbolDeclaration(uri),
            Self::ImportModule(uri) => DocumentElementRef::ImportModule(uri),
            Self::Section(s) => DocumentElementRef::Section(s),
            Self::SkipSection(e) => DocumentElementRef::SkipSection(e),
            Self::Paragraph(p) => DocumentElementRef::Paragraph(p),
            Self::Problem(p) => DocumentElementRef::Problem(p),
            Self::Slide(s) => DocumentElementRef::Slide(s),
            Self::DocumentReference {
                uri,
                target,
                source,
            } => DocumentElementRef::DocumentReference {
                uri,
                target,
                source: *source,
            },
            Self::Notation(n) => DocumentElementRef::Notation(n),
            Self::VariableDeclaration(v) => DocumentElementRef::VariableDeclaration(v),
            Self::VariableNotation(n) => DocumentElementRef::VariableNotation(n),
            Self::Definiendum { range, uri, source } => DocumentElementRef::Definiendum {
                range: *range,
                uri,
                source: *source,
            },
            Self::SymbolReference {
                range,
                uri,
                notation,
                source,
            } => DocumentElementRef::SymbolReference {
                range: *range,
                uri,
                notation: notation.as_ref(),
                source: *source,
            },
            Self::VariableReference {
                range,
                uri,
                notation,
                source,
            } => DocumentElementRef::VariableReference {
                range: *range,
                uri,
                notation: notation.as_ref(),
                source: *source,
            },
            Self::Term(t) => DocumentElementRef::Term(t),
        }
    }
}

impl<'e> DocumentElementRef<'e> {
    #[must_use]
    pub fn opaque_children(
        &self,
    ) -> Option<impl ExactSizeIterator<Item = DocumentElementRef<'e>> + DoubleEndedIterator + use<'e>>
    {
        match self {
            //Self::SetSectionLevel(_)
            Self::UseModule { .. }
            | Self::SymbolDeclaration(_)
            | Self::ImportModule(_)
            | Self::Definiendum { .. }
            | Self::SymbolReference { .. }
            | Self::VariableReference { .. }
            | Self::Section(_)
            | Self::Paragraph(_)
            | Self::Problem(_)
            | Self::VariableDeclaration(_)
            | Self::Slide { .. }
            | Self::DocumentReference { .. }
            | Self::Notation { .. }
            | Self::VariableNotation { .. }
            | Self::Term { .. } => None,
            Self::Module { children, .. }
            | Self::MathStructure { children, .. }
            | Self::Extension { children, .. }
            | Self::Morphism { children, .. }
            | Self::SkipSection(children) => Some(children.iter().map(|e| e.as_ref())),
        }
    }
    #[must_use]
    pub const fn element_uri(self) -> Option<&'e DocumentElementUri> {
        Some(match self {
            //Self::SetSectionLevel(_)
            Self::UseModule { .. }
            | Self::Module { .. }
            | Self::MathStructure { .. }
            | Self::Extension { .. }
            | Self::Morphism { .. }
            | Self::SymbolDeclaration(_)
            | Self::ImportModule(_)
            | Self::SkipSection(_)
            | Self::Definiendum { .. }
            | Self::SymbolReference { .. }
            | Self::VariableReference { .. } => return None,
            Self::Section(s) => &s.uri,
            Self::Slide(s) => &s.uri,
            Self::Paragraph(s) => &s.uri,
            Self::Problem(s) => &s.uri,
            Self::VariableDeclaration(s) => &s.uri,
            Self::DocumentReference { uri, .. }
            | Self::Notation(NotationReference { uri, .. })
            | Self::VariableNotation(VariableNotationReference { uri, .. })
            | Self::Term(DocumentTerm { uri, .. }) => uri,
        })
    }
}

#[cfg(feature = "rdf")]
#[allow(clippy::large_enum_variant)]
enum RdfIterator<
    'e,
    S: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    Pa: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    Pr: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    V: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    VN: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    N: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    T: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    Sl: Iterator<Item = ulo::rdf_types::Triple> + 'e,
> {
    #[allow(dead_code)]
    Empty(DocumentElementRef<'e>),
    Children(Box<dyn Iterator<Item = ulo::rdf_types::Triple> + 'e>),
    Section(S),
    Slide(Sl),
    Paragraph(Pa),
    Problem(Pr),
    Notation(N),
    VarNotation(VN),
    Var(V),
    Term(T),
}
#[cfg(feature = "rdf")]
impl<
    'e,
    S: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    Pa: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    Pr: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    V: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    VN: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    N: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    T: Iterator<Item = ulo::rdf_types::Triple> + 'e,
    Sl: Iterator<Item = ulo::rdf_types::Triple> + 'e,
> Iterator for RdfIterator<'e, S, Pa, Pr, V, VN, N, T, Sl>
{
    type Item = ulo::rdf_types::Triple;
    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Empty(_) => None,
            Self::Children(c) => c.next(),
            Self::Section(s) => s.next(),
            Self::Paragraph(p) => p.next(),
            Self::Problem(p) => p.next(),
            Self::Var(v) => v.next(),
            Self::Notation(n) => n.next(),
            Self::VarNotation(n) => n.next(),
            Self::Term(t) => t.next(),
            Self::Slide(s) => s.next(),
        }
    }
}

#[cfg(feature = "deepsize")]
impl deepsize::DeepSizeOf for DocumentElement {
    fn deep_size_of_children(&self, context: &mut deepsize::Context) -> usize {
        match self {
            Self::Module { children, .. }
            | Self::MathStructure { children, .. }
            | Self::Extension { children, .. }
            | Self::Morphism { children, .. }
            | Self::SkipSection(children) => children
                .iter()
                .map(|c| std::mem::size_of_val(c) + c.deep_size_of_children(context))
                .sum::<usize>(),
            Self::Slide(s) => s.deep_size_of_children(context),
            Self::Section(s) => s.deep_size_of_children(context),
            Self::Paragraph(s) => s.deep_size_of_children(context),
            Self::Problem(s) => s.deep_size_of_children(context),
            Self::VariableDeclaration(s) => s.deep_size_of_children(context),
            Self::Term(t) => t.term.deep_size_of_children(context),
            _ => 0,
        }
    }
}
