use std::borrow::Borrow;

use ftml_uris::{Language, ModuleUri, SymbolUri};

use crate::{
    domain::{
        HasDeclarations, SharedDeclaration,
        declarations::{
            AnyDeclarationRef, Declaration, IsDeclaration,
            morphisms::Morphism,
            structures::{MathStructure, StructureExtension},
        },
    },
    utils::{RefTree, SharedArc, SourceRange},
};

#[derive(Clone, Hash, Debug, PartialEq, Eq)]
pub enum ModuleLike {
    Module(Module),
    Structure(SharedDeclaration<MathStructure>),
    Extension(SharedDeclaration<StructureExtension>),
    Nested(SharedDeclaration<NestedModule>),
    Morphism(SharedDeclaration<Morphism>),
}
impl ModuleLike {
    pub fn get_as<T: IsDeclaration>(
        &self,
        name: &ftml_uris::UriName,
    ) -> Option<SharedDeclaration<T>> {
        match self {
            Self::Module(m) => m.get_as(name),
            Self::Structure(s) => {
                SharedArc::inherit::<_, _>(s.clone().0, |s| s.find(name.steps()).ok_or(()))
                    .ok()
                    .map(SharedDeclaration)
            }
            Self::Extension(s) => {
                SharedArc::inherit::<_, _>(s.clone().0, |s| s.find(name.steps()).ok_or(()))
                    .ok()
                    .map(SharedDeclaration)
            }
            Self::Nested(s) => {
                SharedArc::inherit::<_, _>(s.clone().0, |s| s.find(name.steps()).ok_or(()))
                    .ok()
                    .map(SharedDeclaration)
            }
            Self::Morphism(s) => {
                SharedArc::inherit::<_, _>(s.clone().0, |s| s.find(name.steps()).ok_or(()))
                    .ok()
                    .map(SharedDeclaration)
            }
        }
    }

    #[allow(clippy::useless_let_if_seq)]
    pub fn topo_sort(
        mut new: Vec<ModuleUri>,
        sorted: &mut Vec<ModuleLike>,
        mut get: impl FnMut(&ModuleUri) -> Option<ModuleLike>,
    ) -> usize {
        let mut added = 0;
        while let Some(uri) = new.last() {
            if sorted.iter().any(|ml| ml.domain_uri().equivalent(uri)) {
                let _ = new.pop();
                continue;
            }
            let Some(m) = get(uri) else {
                let _ = new.pop();
                continue;
            };
            let curr = new.len();
            //println!("Sorting {uri}");

            let mut changed = false;
            for e in m.dfs() {
                let AnyDeclarationRef::Import { uri, .. } = e else {
                    continue;
                };
                if sorted.iter().any(|ml| ml.domain_uri().equivalent(uri)) {
                    continue;
                }
                new.insert(curr, uri.clone());
                changed = true;
            }
            if !changed {
                let _ = new.pop();
                sorted.push(m);
                added += 1;
            }
        }
        added
    }
}
impl From<Module> for ModuleLike {
    #[inline]
    fn from(value: Module) -> Self {
        Self::Module(value)
    }
}
impl From<SharedDeclaration<MathStructure>> for ModuleLike {
    #[inline]
    fn from(value: SharedDeclaration<MathStructure>) -> Self {
        Self::Structure(value)
    }
}
impl From<SharedDeclaration<StructureExtension>> for ModuleLike {
    #[inline]
    fn from(value: SharedDeclaration<StructureExtension>) -> Self {
        Self::Extension(value)
    }
}
impl From<SharedDeclaration<Morphism>> for ModuleLike {
    #[inline]
    fn from(value: SharedDeclaration<Morphism>) -> Self {
        Self::Morphism(value)
    }
}
impl crate::__private::Sealed for ModuleLike {}
impl HasDeclarations for ModuleLike {
    type DeclIter<'a>
        = super::DeclarationsIter<'a>
    where
        Self: 'a;
    fn declarations(&self) -> Self::DeclIter<'_> {
        use super::DeclIter;
        match self {
            Self::Module(m) => m.declarations().either(),
            Self::Structure(s) => s.declarations().either(),
            Self::Extension(e) => e.declarations().either(),
            Self::Morphism(m) => m.declarations().either(),
            Self::Nested(n) => n.declarations().either(),
        }
    }
    fn domain_uri(&self) -> ftml_uris::DomainUriRef<'_> {
        match self {
            Self::Module(m) => ftml_uris::DomainUriRef::Module(&m.uri),
            Self::Structure(s) => ftml_uris::DomainUriRef::Symbol(&s.uri),
            Self::Extension(s) => ftml_uris::DomainUriRef::Symbol(&s.uri),
            Self::Morphism(s) => ftml_uris::DomainUriRef::Symbol(&s.uri),
            Self::Nested(s) => ftml_uris::DomainUriRef::Symbol(&s.uri),
        }
    }
    fn initialize(
        &self,
        get: &mut dyn FnMut(&ModuleUri) -> Option<ModuleLike>,
    ) -> Result<(), ModuleUri> {
        match self {
            Self::Module(m) => m.initialize(get),
            Self::Structure(s) => s.initialize(get),
            Self::Extension(s) => s.initialize(get),
            Self::Morphism(s) => s.initialize(get),
            Self::Nested(s) => s.initialize(get),
        }
    }
    /*
    async fn initialize_async<E: std::fmt::Display, F, G: Fn(&ModuleUri) -> F + Send>(
        &self,
        get: &G,
    ) where
        F: Future<Output = Result<ModuleLike, E>> + Send,
    {
        match self {
            Self::Module(m) => m.initialize_async(get).await,
            Self::Structure(s) => s.initialize_async(get).await,
            Self::Extension(s) => s.initialize_async(get).await,
            Self::Morphism(s) => s.initialize_async(get).await,
            Self::Nested(s) => s.initialize_async(get).await,
        }
    }
    */
}
impl crate::Ftml for ModuleLike {
    #[cfg(feature = "rdf")]
    fn triples(&self) -> impl IntoIterator<Item = ulo::rdf_types::Triple> {
        use either_of::EitherOf5::{A, B, C, D, E};
        match self {
            Self::Module(m) => A(m.triples().into_iter()),
            Self::Structure(s) => B(s.triples().into_iter()),
            Self::Extension(e) => C(e.triples().into_iter()),
            Self::Morphism(m) => D(m.triples().into_iter()),
            Self::Nested(n) => E(n.triples().into_iter()),
        }
    }
    fn source_range(&self) -> SourceRange {
        match self {
            Self::Module(m) => m.source_range(),
            Self::Structure(s) => s.source_range(),
            Self::Extension(s) => s.source_range(),
            Self::Morphism(s) => s.source_range(),
            Self::Nested(s) => s.source_range(),
        }
    }
}

impl RefTree for ModuleLike {
    type Child<'a>
        = AnyDeclarationRef<'a>
    where
        Self: 'a;
    #[inline]
    fn tree_children(&self) -> impl Iterator<Item = Self::Child<'_>> {
        super::DeclIter::either(self.declarations())
    }
}

#[derive(Clone, Hash, PartialEq, Eq, Debug)]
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
pub struct ModuleData {
    pub uri: ModuleUri,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub meta_module: Option<ModuleUri>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub signature: Option<Language>,
    pub declarations: Box<[Declaration]>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub source: SourceRange,
}
impl crate::__private::Sealed for ModuleData {}
impl ModuleData {
    #[inline]
    #[must_use]
    pub fn close(self) -> Module {
        Module(triomphe::Arc::new(self))
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema),schema(value_type=ModuleData))]
pub struct Module(
    #[cfg_attr(feature = "utoipa", schema(inline))] pub(crate) triomphe::Arc<ModuleData>,
);
impl std::ops::Deref for Module {
    type Target = ModuleData;
    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl std::hash::Hash for Module {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.uri.hash(state);
    }
}
impl Borrow<ModuleUri> for Module {
    #[inline]
    fn borrow(&self) -> &ModuleUri {
        &self.uri
    }
}
impl RefTree for Module {
    type Child<'a>
        = AnyDeclarationRef<'a>
    where
        Self: 'a;
    #[inline]
    fn tree_children(&self) -> impl Iterator<Item = Self::Child<'_>> {
        self.declarations()
    }
}
impl RefTree for ModuleData {
    type Child<'a>
        = AnyDeclarationRef<'a>
    where
        Self: 'a;
    #[inline]
    fn tree_children(&self) -> impl Iterator<Item = Self::Child<'_>> {
        self.declarations()
    }
}

impl HasDeclarations for ModuleData {
    type DeclIter<'a>
        = std::iter::Map<
        std::slice::Iter<'a, Declaration>,
        fn(&'a Declaration) -> AnyDeclarationRef<'a>,
    >
    where
        Self: 'a;
    #[inline]
    fn declarations(&self) -> Self::DeclIter<'_> {
        self.declarations.iter().map(Declaration::as_ref)
    }
    #[inline]
    fn domain_uri(&self) -> ftml_uris::DomainUriRef<'_> {
        ftml_uris::DomainUriRef::Module(&self.uri)
    }
}
impl crate::Ftml for ModuleData {
    #[cfg(feature = "rdf")]
    fn triples(&self) -> impl IntoIterator<Item = ulo::rdf_types::Triple> {
        use arrayvec::ArrayVec;
        use ftml_uris::FtmlUri;
        use ulo::triple;
        let iri = self.uri.to_iri();

        let mut others = ArrayVec::<_, 3>::new();
        if let Some(meta) = &self.meta_module {
            others.push(triple!(<(iri.clone())> ulo:has_meta_theory <(meta.to_iri())>));
        }
        if let Some(sig) = &self.signature {
            others.push(triple!(<(iri.clone())> ulo:has_signature = (sig.to_string())));
        }
        others.push(triple!(<(iri.clone())> : ulo:theory));
        others
            .into_iter()
            .chain(self.declarations().filter_map(move |e| match e {
                AnyDeclarationRef::Import { uri, .. } => {
                    Some(triple!(<(iri.clone())> ulo:imports <(uri.to_iri())>))
                }
                AnyDeclarationRef::Extension(e) => {
                    Some(triple!(<(iri.clone())> ulo:declares <(e.uri.to_iri())>))
                }
                AnyDeclarationRef::MathStructure(e) => {
                    Some(triple!(<(iri.clone())> ulo:declares <(e.uri.to_iri())>))
                }
                AnyDeclarationRef::Morphism(e) => {
                    Some(triple!(<(iri.clone())> ulo:declares <(e.uri.to_iri())>))
                }
                AnyDeclarationRef::NestedModule(e) => {
                    Some(triple!(<(iri.clone())> ulo:declares <(e.uri.to_iri())>))
                }
                AnyDeclarationRef::Symbol(e) => {
                    Some(triple!(<(iri.clone())> ulo:declares <(e.uri.to_iri())>))
                }
                AnyDeclarationRef::Rule { .. } => None,
            }))
    }
    #[inline]
    fn source_range(&self) -> SourceRange {
        self.source
    }
}

#[derive(Clone, Hash, PartialEq, Eq, Debug)]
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
pub struct NestedModule {
    pub uri: SymbolUri,
    #[cfg_attr(feature = "utoipa", schema(no_recursion))]
    pub declarations: Box<[Declaration]>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub source: SourceRange,
}
impl crate::__private::Sealed for NestedModule {}
impl crate::Ftml for NestedModule {
    #[cfg(feature = "rdf")]
    fn triples(&self) -> impl IntoIterator<Item = ulo::rdf_types::Triple> {
        use ftml_uris::FtmlUri;
        use ulo::triple;
        let iri = self.uri.to_iri();

        std::iter::once(triple!(<(iri.clone())> : ulo:theory)).chain(
            self.declarations().filter_map(move |e| match e {
                AnyDeclarationRef::Import { uri, .. } => {
                    Some(triple!(<(iri.clone())> ulo:imports <(uri.to_iri())>))
                }
                AnyDeclarationRef::Extension(e) => {
                    Some(triple!(<(iri.clone())> ulo:declares <(e.uri.to_iri())>))
                }
                AnyDeclarationRef::MathStructure(e) => {
                    Some(triple!(<(iri.clone())> ulo:declares <(e.uri.to_iri())>))
                }
                AnyDeclarationRef::Morphism(e) => {
                    Some(triple!(<(iri.clone())> ulo:declares <(e.uri.to_iri())>))
                }
                AnyDeclarationRef::NestedModule(e) => {
                    Some(triple!(<(iri.clone())> ulo:declares <(e.uri.to_iri())>))
                }
                AnyDeclarationRef::Symbol(e) => {
                    Some(triple!(<(iri.clone())> ulo:declares <(e.uri.to_iri())>))
                }
                AnyDeclarationRef::Rule { .. } => None,
            }),
        )
    }
    #[inline]
    fn source_range(&self) -> SourceRange {
        self.source
    }
}
impl HasDeclarations for NestedModule {
    type DeclIter<'a>
        = std::iter::Map<
        std::slice::Iter<'a, Declaration>,
        fn(&'a Declaration) -> AnyDeclarationRef<'a>,
    >
    where
        Self: 'a;
    #[inline]
    fn declarations(&self) -> Self::DeclIter<'_> {
        //impl ExactSizeIterator<Item = AnyDeclarationRef<'_>> + DoubleEndedIterator {
        self.declarations.iter().map(Declaration::as_ref)
    }
    #[inline]
    fn domain_uri(&self) -> ftml_uris::DomainUriRef<'_> {
        ftml_uris::DomainUriRef::Symbol(&self.uri)
    }
}
impl IsDeclaration for NestedModule {
    #[inline]
    fn uri(&self) -> Option<&SymbolUri> {
        Some(&self.uri)
    }
    fn from_declaration(decl: AnyDeclarationRef<'_>) -> Option<&Self> {
        if let AnyDeclarationRef::NestedModule(m) = decl {
            Some(m)
        } else {
            None
        }
    }
    #[inline]
    fn as_ref(&self) -> AnyDeclarationRef<'_> {
        AnyDeclarationRef::NestedModule(self)
    }
    /*
    #[inline]
    fn elaborated_from(&self) -> Option<&SymbolUri> {
        None
    }
    */
}

impl Module {
    /// includes self
    pub fn dependencies(&self, get: impl Fn(&ModuleUri) -> Option<Module>) -> Vec<ModuleUri> {
        let mut ret = Vec::new();
        Self::topo_sort(vec![self.uri.clone()], &mut ret, get);
        ret
    }
    #[allow(clippy::useless_let_if_seq)]
    pub fn topo_sort(
        mut new: Vec<ModuleUri>,
        sorted: &mut Vec<ModuleUri>,
        get: impl Fn(&ModuleUri) -> Option<Module>,
    ) -> usize {
        let mut added = 0;
        while let Some(uri) = new.last() {
            if !uri.is_top() || sorted.contains(uri) {
                let _ = new.pop();
                continue;
            }
            let Some(m) = get(uri) else {
                // SAFETY: uris.last() == Some(uri)
                sorted.push(unsafe { new.pop().unwrap_unchecked() });
                added += 1;
                continue;
            };
            let curr = new.len();
            //println!("Sorting {uri}");

            let mut changed = false;
            if let Some(e) = m.meta_module.as_ref()
                && !sorted.contains(e)
            {
                new.insert(curr, e.clone());
                changed = true;
            }
            for e in m.dfs() {
                let AnyDeclarationRef::Import { uri, .. } = e else {
                    continue;
                };
                if !uri.is_top() || sorted.contains(uri) {
                    continue;
                }
                new.insert(curr, uri.clone());
                changed = true;
            }
            if !changed {
                // SAFETY: uris.last() == Some(uri)
                sorted.push(unsafe { new.pop().unwrap_unchecked() });
                added += 1;
            }
        }
        added
    }
}

#[cfg(feature = "serde-lite")]
mod serde_lt_impl {
    use crate::domain::modules::ModuleData;
    use ftml_uris::UriName;

    impl serde_lite::Serialize for super::Module {
        #[inline]
        fn serialize(&self) -> Result<serde_lite::Intermediate, serde_lite::Error> {
            self.0.serialize()
        }
    }
    impl serde_lite::Deserialize for super::Module {
        fn deserialize(val: &serde_lite::Intermediate) -> Result<Self, serde_lite::Error>
        where
            Self: Sized,
        {
            Ok(Self(triomphe::Arc::new(ModuleData::deserialize(val)?)))
        }
    }
    impl serde_lite::Serialize for super::ModuleLike {
        fn serialize(&self) -> Result<serde_lite::Intermediate, serde_lite::Error> {
            match self {
                Self::Module(m) => (m, None::<&UriName>).serialize(),
                Self::Structure(s) => {
                    (s.0.outer(), Some(s.uri.clone().simple_module().name())).serialize()
                }
                Self::Extension(s) => {
                    (s.0.outer(), Some(s.uri.clone().simple_module().name())).serialize()
                }
                Self::Nested(s) => {
                    (s.0.outer(), Some(s.uri.clone().simple_module().name())).serialize()
                }
                Self::Morphism(s) => {
                    (s.0.outer(), Some(s.uri.clone().simple_module().name())).serialize()
                }
            }
        }
    }
    impl serde_lite::Deserialize for super::ModuleLike {
        fn deserialize(val: &serde_lite::Intermediate) -> Result<Self, serde_lite::Error>
        where
            Self: Sized,
        {
            type T = (super::Module, Option<UriName>);
            let (m, o) = T::deserialize(val)?;
            if let Some(name) = o {
                m.as_module_like(&name).ok_or_else(move || {
                    serde_lite::Error::custom(format_args!(
                        "module does not contain element named {name}"
                    ))
                })
            } else {
                Ok(Self::Module(m))
            }
        }
    }
}

#[cfg(feature = "serde")]
mod serde_impl {
    use ftml_uris::UriName;

    use crate::domain::modules::ModuleData;

    impl<Context> bincode::Decode<Context> for super::Module {
        fn decode<D: bincode::de::Decoder<Context = Context>>(
            decoder: &mut D,
        ) -> Result<Self, bincode::error::DecodeError> {
            ModuleData::decode(decoder).map(|d| Self(triomphe::Arc::new(d)))
        }
    }
    impl bincode::Encode for super::Module {
        fn encode<E: bincode::enc::Encoder>(
            &self,
            encoder: &mut E,
        ) -> Result<(), bincode::error::EncodeError> {
            self.0.encode(encoder)
        }
    }

    impl serde::Serialize for super::Module {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: serde::Serializer,
        {
            self.0.serialize(serializer)
        }
    }
    impl<'de> serde::Deserialize<'de> for super::Module {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            ModuleData::deserialize(deserializer).map(|d| Self(triomphe::Arc::new(d)))
        }
    }

    impl serde::Serialize for super::ModuleLike {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: serde::Serializer,
        {
            match self {
                Self::Module(m) => (m, None::<&UriName>).serialize(serializer),
                Self::Structure(s) => {
                    (s.0.outer(), Some(s.uri.clone().simple_module().name())).serialize(serializer)
                }
                Self::Extension(s) => {
                    (s.0.outer(), Some(s.uri.clone().simple_module().name())).serialize(serializer)
                }
                Self::Nested(s) => {
                    (s.0.outer(), Some(s.uri.clone().simple_module().name())).serialize(serializer)
                }
                Self::Morphism(s) => {
                    (s.0.outer(), Some(s.uri.clone().simple_module().name())).serialize(serializer)
                }
            }
        }
    }
    impl<'de> serde::Deserialize<'de> for super::ModuleLike {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: serde::Deserializer<'de>,
        {
            type T = (super::Module, Option<UriName>);
            let (m, o) = T::deserialize(deserializer)?;
            if let Some(name) = o {
                m.as_module_like(&name).ok_or_else(move || {
                    serde::de::Error::custom(format_args!(
                        "module does not contain element named {name}"
                    ))
                })
            } else {
                Ok(Self::Module(m))
            }
        }
    }
}

#[cfg(feature = "deepsize")]
impl deepsize::DeepSizeOf for ModuleLike {
    fn deep_size_of_children(&self, context: &mut deepsize::Context) -> usize {
        match self {
            Self::Module(m) => m.deep_size_of_children(context),
            Self::Nested(n) => n.deep_size_of_children(context),
            Self::Structure(s) => s.deep_size_of_children(context),
            Self::Extension(e) => e.deep_size_of_children(context),
            Self::Morphism(m) => m.deep_size_of_children(context),
        }
    }
}

#[cfg(feature = "deepsize")]
impl deepsize::DeepSizeOf for ModuleData {
    fn deep_size_of_children(&self, context: &mut deepsize::Context) -> usize {
        self.declarations
            .iter()
            .map(|v| std::mem::size_of_val(v) + v.deep_size_of_children(context))
            .sum::<usize>()
    }
}

#[cfg(feature = "deepsize")]
impl deepsize::DeepSizeOf for Module {
    fn deep_size_of_children(&self, context: &mut deepsize::Context) -> usize {
        std::mem::size_of::<ModuleData>() + self.0.deep_size_of_children(context)
    }
}

#[cfg(feature = "deepsize")]
impl deepsize::DeepSizeOf for NestedModule {
    fn deep_size_of_children(&self, context: &mut deepsize::Context) -> usize {
        self.declarations
            .iter()
            .map(|v| std::mem::size_of_val(v) + v.deep_size_of_children(context))
            .sum::<usize>()
    }
}
