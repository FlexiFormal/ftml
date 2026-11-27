use ftml_uris::{Id, SymbolUri};
use smallvec::SmallVec;
use std::str::FromStr;

use crate::{
    domain::declarations::{AnyDeclarationRef, IsDeclaration, IsSymbol},
    terms::{ArgumentMode, Term, TermContainer},
    utils::{Permutation, SourceRange},
};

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
pub struct Symbol {
    pub uri: SymbolUri,
    pub data: Box<SymbolData>,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq, Default)]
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
pub struct SymbolData {
    pub arity: ArgumentSpec,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub macroname: Option<Id>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub role: Box<[Id]>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub tp: TermContainer,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub df: TermContainer,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub return_type: Option<Term>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub argument_types: Box<[Term]>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub assoctype: Option<AssocType>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub reordering: Option<Permutation>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub source: SourceRange,
    //#[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    //pub elaborated_from: Option<SymbolUri>,
}

impl crate::__private::Sealed for Symbol {}
impl crate::Ftml for Symbol {
    #[cfg(feature = "rdf")]
    #[allow(clippy::enum_glob_use)]
    fn triples(&self) -> impl IntoIterator<Item = ulo::rdf_types::Triple> {
        use crate::terms::IsTerm;
        use either_of::EitherOf6::*;
        use ftml_uris::FtmlUri;
        use rustc_hash::FxHashSet;
        use ulo::triple;
        let iri = self.uri.to_iri();
        macro_rules! syms {
            ($e:expr) => {{
                let iri2 = iri.clone();
                $e.symbols().collect::<FxHashSet<_>>().into_iter()
                    .map(move |s| triple!(<(iri2.clone())> dc:hasPart <(s.to_iri())>))
            }};
        }
        match (self.data.tp.get_parsed(), self.data.df.get_parsed()) {
            (Some(Term::Symbol { uri: tp, .. }), Some(df)) => A(syms!(df).chain([
                triple!(<(iri.clone())> : ulo:declaration),
                triple!(<(iri)> ulo:has_type  <(tp.to_iri())>),
            ])),
            (Some(tp), Some(df)) => B(syms!(tp)
                .chain(syms!(df))
                .chain(std::iter::once(triple!(<(iri)> : ulo:declaration)))),
            (Some(Term::Symbol { uri: tp, .. }), _) => C([
                triple!(<(iri.clone())> : ulo:declaration),
                triple!(<(iri)> ulo:has_type  <(tp.to_iri())>),
            ]
            .into_iter()),
            (Some(tp), _) => {
                D(syms!(tp).chain(std::iter::once(triple!(<(iri)> : ulo:declaration))))
            }
            (_, Some(df)) => {
                E(syms!(df).chain(std::iter::once(triple!(<(iri)> : ulo:declaration))))
            }
            (None, None) => F(std::iter::once(triple!(<(iri)> : ulo:declaration))),
        }
    }
    #[inline]
    fn source_range(&self) -> SourceRange {
        self.data.source
    }
}
impl IsSymbol for Symbol {
    #[inline]
    fn symbol_uri(&self) -> &SymbolUri {
        &self.uri
    }
    fn from_declaration(decl: AnyDeclarationRef<'_>) -> Option<&Self> {
        match decl {
            AnyDeclarationRef::Symbol(m) => Some(m),
            _ => None,
        }
    }
    #[inline]
    fn as_decl(&self) -> AnyDeclarationRef<'_> {
        AnyDeclarationRef::Symbol(self)
    }
    /*
    fn elaborated_from(&self) -> Option<&SymbolUri> {
        self.data.elaborated_from.as_ref()
    }
    */
}

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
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
pub enum AssocType {
    LeftAssociativeBinary,
    RightAssociativeBinary,
    Conjunctive,
    PairwiseConjunctive,
    Prenex,
}

#[derive(thiserror::Error, Debug)]
#[error("invalid assoc type for symbol")]
pub struct InvalidAssocType;

impl FromStr for AssocType {
    type Err = InvalidAssocType;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "binl" | "bin" => Ok(Self::LeftAssociativeBinary),
            "binr" => Ok(Self::RightAssociativeBinary),
            "conj" => Ok(Self::Conjunctive),
            "pwconj" => Ok(Self::PairwiseConjunctive),
            "pre" => Ok(Self::Prenex),
            _ => Err(InvalidAssocType),
        }
    }
}

#[derive(Clone, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "typescript", derive(tsify::Tsify))]
#[cfg_attr(feature = "typescript", tsify(into_wasm_abi, from_wasm_abi))]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema),schema(value_type=Vec<ArgumentMode>))]
pub struct ArgumentSpec(
    #[cfg_attr(feature = "typescript", tsify(type = "ArgumentMode[]"))]
    pub(crate)  SmallVec<ArgumentMode, 8>,
);
impl std::fmt::Debug for ArgumentSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut ls = f.debug_list();
        for a in &self.0 {
            ls.entry(a);
        }
        ls.finish()
    }
}

#[cfg(feature = "serde-lite")]
mod serdelt_impl {
    use smallvec::SmallVec;

    use crate::terms::ArgumentMode;

    impl serde_lite::Serialize for super::ArgumentSpec {
        #[inline]
        fn serialize(&self) -> Result<serde_lite::Intermediate, serde_lite::Error> {
            self.0.as_slice().serialize()
        }
    }
    impl serde_lite::Deserialize for super::ArgumentSpec {
        fn deserialize(val: &serde_lite::Intermediate) -> Result<Self, serde_lite::Error>
        where
            Self: Sized,
        {
            match val {
                serde_lite::Intermediate::Array(v) => {
                    let mut r = SmallVec::new();
                    for v in v {
                        r.push(ArgumentMode::deserialize(v)?);
                    }
                    Ok(Self(r))
                }
                _ => Err(serde_lite::Error::InvalidValue(std::borrow::Cow::Borrowed(
                    "expected array for smallvec",
                ))),
            }
        }
    }
}

#[cfg(feature = "serde")]
mod bincode_impl {
    use super::{ArgumentMode, ArgumentSpec};

    impl<Context> bincode::Decode<Context> for ArgumentSpec {
        fn decode<D: bincode::de::Decoder<Context = Context>>(
            decoder: &mut D,
        ) -> Result<Self, bincode::error::DecodeError> {
            let v: Vec<ArgumentMode> = Vec::decode(decoder)?;
            Ok(Self(v.into()))
        }
    }
    impl<'de, Context> bincode::BorrowDecode<'de, Context> for ArgumentSpec {
        fn borrow_decode<D: bincode::de::BorrowDecoder<'de, Context = Context>>(
            decoder: &mut D,
        ) -> Result<Self, bincode::error::DecodeError> {
            let v: Vec<ArgumentMode> = Vec::borrow_decode(decoder)?;
            Ok(Self(v.into()))
        }
    }
    impl bincode::Encode for ArgumentSpec {
        fn encode<E: bincode::enc::Encoder>(
            &self,
            encoder: &mut E,
        ) -> Result<(), bincode::error::EncodeError> {
            self.0.as_slice().encode(encoder)
        }
    }
}

impl IntoIterator for ArgumentSpec {
    type Item = ArgumentMode;
    type IntoIter = smallvec::IntoIter<ArgumentMode, 8>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl ArgumentSpec {
    #[inline]
    #[allow(clippy::cast_possible_truncation)]
    #[must_use]
    pub const fn num(&self) -> u8 {
        self.0.len() as u8
    }

    #[inline]
    #[must_use]
    pub fn iter(
        &self,
    ) -> impl std::iter::DoubleEndedIterator<Item = ArgumentMode> + std::iter::ExactSizeIterator
    {
        self.0.iter().copied()
    }
}

impl Default for ArgumentSpec {
    #[inline]
    fn default() -> Self {
        Self(SmallVec::new())
    }
}

#[derive(thiserror::Error, Debug)]
#[error("invalid arguments-string for symbol")]
pub struct InvalidArgumentSpec;

impl FromStr for ArgumentSpec {
    type Err = InvalidArgumentSpec;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Ok(u) = s.parse::<u8>() {
            return Ok(Self((0..u).map(|_| ArgumentMode::Simple).collect()));
        }
        let mut ret = SmallVec::new();
        for c in s.bytes() {
            ret.push(match c {
                b'i' => ArgumentMode::Simple,
                b'a' => ArgumentMode::Sequence,
                b'b' => ArgumentMode::BoundVariable,
                b'B' => ArgumentMode::BoundVariableSequence,
                _ => return Err(InvalidArgumentSpec),
            });
        }
        Ok(Self(ret))
    }
}

#[cfg(feature = "deepsize")]
impl deepsize::DeepSizeOf for SymbolData {
    fn deep_size_of_children(&self, context: &mut deepsize::Context) -> usize {
        (self.role.len() * std::mem::size_of::<Id>())
            + self.tp.deep_size_of_children(context)
            + self.df.deep_size_of_children(context)
            + self
                .return_type
                .as_ref()
                .map(|t| t.deep_size_of_children(context))
                .unwrap_or_default()
            + self
                .argument_types
                .iter()
                .map(|t| std::mem::size_of_val(t) + t.deep_size_of_children(context))
                .sum::<usize>()
    }
}

#[cfg(feature = "deepsize")]
impl deepsize::DeepSizeOf for Symbol {
    fn deep_size_of_children(&self, context: &mut deepsize::Context) -> usize {
        std::mem::size_of::<SymbolData>() + self.data.deep_size_of_children(context)
    }
}
