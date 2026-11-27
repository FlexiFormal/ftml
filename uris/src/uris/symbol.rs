use std::{fmt::Write, str::FromStr};

use const_format::concatcp;

use crate::{
    ArchiveUri, BaseUri, FtmlUri, IsDomainUri, ModuleUri, NamedUri, PathUri, UriComponentKind,
    UriKind, UriName, UriWithArchive, UriWithPath, errors::UriParseError,
};

/// A URI that identifies a specific concept.
///
/// A [`SymbolUri`] extends a [`ModuleUri`] with a symbol [`UriName`], creating a complete
/// reference to a symbol within a module. [`SymbolUri`]s have the form:
/// `http://example.com?a=archive&p=path&m=module/name&s=symbol/name`
///
/// The symbol name is hierarchical and can contain forward slashes to represent
/// nested symbols.
///
/// # Examples
///
/// ```
/// # use ftml_uris::prelude::*;
/// # use std::str::FromStr;
/// let symbol_uri = SymbolUri::from_str("http://example.com?a=math&m=algebra/groups&s=cyclic").unwrap();
///
/// assert_eq!(symbol_uri.name.to_string(), "cyclic");
/// assert_eq!(symbol_uri.module_name().to_string(), "algebra/groups");
/// assert_eq!(symbol_uri.archive_id().to_string(), "math");
/// assert_eq!(symbol_uri.base().as_str(), "http://example.com");
/// ```
#[allow(clippy::unsafe_derive_deserialize)]
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(
    feature = "serde",
    derive(
        serde_with::DeserializeFromStr,
        serde_with::SerializeDisplay,
        bincode::Decode,
        bincode::Encode
    )
)]
pub struct SymbolUri {
    /// The hierarchical name of the symbol.
    pub name: UriName,
    /// The module component.
    pub module: ModuleUri,
}
crate::ts!(SymbolUri);
crate::debugdisplay!(SymbolUri);
impl crate::sealed::Sealed for SymbolUri {}

#[cfg(feature = "utoipa")]
impl utoipa::ToSchema for SymbolUri {
    fn name() -> std::borrow::Cow<'static, str> {
        std::borrow::Cow::Borrowed("SymbolUri")
    }
    fn schemas(
        _: &mut Vec<(
            String,
            utoipa::openapi::RefOr<utoipa::openapi::schema::Schema>,
        )>,
    ) {
    }
}
#[cfg(feature = "utoipa")]
impl utoipa::__dev::ComposeSchema for SymbolUri {
    fn compose(
        _: Vec<utoipa::openapi::RefOr<utoipa::openapi::schema::Schema>>,
    ) -> utoipa::openapi::RefOr<utoipa::openapi::schema::Schema> {
        utoipa::openapi::ObjectBuilder::new()
            .schema_type(
                utoipa::openapi::schema::SchemaType::new(
                    utoipa::openapi::schema::Type::String,
                ),
            )
            .description(
                Some("A URI that identifies a specific concept; of the form [`BaseUri`](#ftml/models/BaseUri)`?a=`[`ArchiveId`](#ftml/models/ArchiveId)[`&p=`[`UriPath`](#ftml/models/UriPath)]`&m=`[`UriName`](#ftml/models/UriName)`&s=`[`UriName`](#ftml/models/UriName)"),
            )
            .examples([
                ::serde_json::Value::String("https://mathhub.info/?a=FTML/examples&m=fuzzyset&s=fuzzy set".to_string()),
                ::serde_json::Value::String("https://mathhub.info/?a=FTML/math&p=sets&m=set&s=set".to_string()),
                ::serde_json::Value::String("http://example.com?a=math&m=algebra/groups&s=cyclic".to_string()),
            ])
            .into()
    }
}

impl std::fmt::Display for SymbolUri {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}&{}={}", self.module, Self::SEPARATOR, self.name)
    }
}

impl SymbolUri {
    pub(crate) const SEPARATOR: char = 's';

    /// Whether self is a prefix of other, disregarding the boundary between module name and symbol name.
    ///
    /// # Examples
    /// ```
    /// # use ftml_uris::prelude::*;
    /// # use std::str::FromStr;
    /// let symbol_uri = SymbolUri::from_str("http://example.com?a=archive&p=path&m=some/module&s=symbol/name").unwrap();
    /// let other_uri = SymbolUri::from_str("http://example.com?a=archive&p=path&m=some&s=module/symbol/name/inner").unwrap();
    /// assert!(symbol_uri.contains(&other_uri));
    /// ````
    #[must_use]
    pub fn contains(&self, other: &Self) -> bool {
        if self.module.path != other.module.path {
            return false;
        }
        let this = self.module.name.steps().chain(self.name.steps());
        let mut other = other.module.name.steps().chain(other.name.steps());
        for s in this {
            let Some(o) = other.next() else {
                return false;
            };
            if s != o {
                return false;
            }
        }
        true
    }

    /// Whether self is equivalent to other, disregarding the boundary between module name and symbol name.
    ///
    /// # Examples
    /// ```
    /// # use ftml_uris::prelude::*;
    /// # use std::str::FromStr;
    /// let symbol_uri = SymbolUri::from_str("http://example.com?a=archive&p=path&m=some/module&s=symbol/name").unwrap();
    /// let other_uri = SymbolUri::from_str("http://example.com?a=archive&p=path&m=some&s=module/symbol/name").unwrap();
    /// assert!(symbol_uri.contains(&other_uri));
    /// ````
    #[must_use]
    pub fn equivalent(&self, other: &Self) -> bool {
        if self.module.path != other.module.path {
            return false;
        }
        let this = self.module.name.steps().chain(self.name.steps());
        let mut other = other.module.name.steps().chain(other.name.steps());
        for s in this {
            let Some(o) = other.next() else {
                return false;
            };
            if s != o {
                return false;
            }
        }
        other.next().is_none()
    }

    /// Returns the name of this symbol.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ftml_uris::prelude::*;
    /// # use std::str::FromStr;
    /// let symbol_uri = SymbolUri::from_str("http://example.com?a=archive&p=path&m=some/module&s=symbol/name").unwrap();
    /// assert_eq!(symbol_uri.name().as_ref(),"symbol/name");
    /// ````
    #[inline]
    #[must_use]
    pub const fn name(&self) -> &UriName {
        &self.name
    }

    /// Converts this symbol into a [`ModuleUri`].
    ///
    /// Concatenates the name of this symbol to the name of the containing module, generating
    /// a [`ModuleUri`] for a nested module / structure / morphism with the name of this symbol.
    ///
    /// # Examples
    ///
    /// ```
    /// # use ftml_uris::prelude::*;
    /// # use std::str::FromStr;
    /// let symbol_uri = SymbolUri::from_str("http://example.com?a=archive&p=path&m=some/module&s=symbol/name").unwrap();
    /// let as_module = symbol_uri.into_module();
    /// assert_eq!(as_module.to_string(),"http://example.com?a=archive&p=path&m=some/module/symbol/name");
    /// ````
    #[must_use]
    #[inline]
    pub fn into_module(self) -> ModuleUri {
        self.module / &self.name
    }

    /// Transforms this uri to have a simple module name, by prefixing all
    /// later name segments to the symbol name;
    /// e.g. transforms `&m=a/b&s=c/d` into `&m=a&s=b/c/d`:
    ///
    /// # Examples
    ///
    /// ```
    /// # use ftml_uris::prelude::*;
    /// # use std::str::FromStr;
    /// let symbol_uri = SymbolUri::from_str("http://example.com?a=archive&p=path&m=some/module&s=symbol/name").unwrap();
    /// let as_module = symbol_uri.simple_module();
    /// assert_eq!(as_module.to_string(),"http://example.com?a=archive&p=path&m=some&s=module/symbol/name");
    /// ````
    #[must_use]
    pub fn as_simple_module(&self) -> std::borrow::Cow<'_, Self> {
        if self.module.is_top() {
            return std::borrow::Cow::Borrowed(self);
        }
        // SAFETY: first segment is valid name
        let first = unsafe { self.module.name.first().parse().unwrap_unchecked() };
        let mut reststr =
            String::with_capacity(self.module.name.steps().skip(1).map(|s| s.len() + 1).sum());
        for s in self.module.name.steps().skip(1) {
            reststr.push_str(s);
            reststr.push('/');
        }
        reststr.push_str(self.name.as_ref());
        let module = ModuleUri {
            name: first,
            path: self.module.path.clone(),
        };
        std::borrow::Cow::Owned(Self {
            module,
            // SAFETY: all segments are valid
            name: unsafe { reststr.parse().unwrap_unchecked() },
        })
    }

    /// Transforms this uri to have a simple module name, by prefixing all
    /// later name segments to the symbol name;
    /// e.g. transforms `&m=a/b&s=c/d` into `&m=a&s=b/c/d`:
    ///
    /// # Examples
    ///
    /// ```
    /// # use ftml_uris::prelude::*;
    /// # use std::str::FromStr;
    /// let symbol_uri = SymbolUri::from_str("http://example.com?a=archive&p=path&m=some/module&s=symbol/name").unwrap();
    /// let as_module = symbol_uri.simple_module();
    /// assert_eq!(as_module.to_string(),"http://example.com?a=archive&p=path&m=some&s=module/symbol/name");
    /// ````
    #[must_use]
    pub fn simple_module(mut self) -> Self {
        if self.module.is_top() {
            return self;
        }
        // SAFETY: first segment is valid name
        let first = unsafe { self.module.name.first().parse().unwrap_unchecked() };
        let mut reststr =
            String::with_capacity(self.module.name.steps().skip(1).map(|s| s.len() + 1).sum());
        for s in self.module.name.steps().skip(1) {
            reststr.push_str(s);
            reststr.push('/');
        }
        reststr.push_str(self.name.as_ref());
        self.module.name = first;
        // SAFETY: all segments are valid
        self.name = unsafe { reststr.parse().unwrap_unchecked() };
        self
    }

    /// Returns this uri's direct parent module, by prefixing all
    /// name segments other than the last to the module name;
    /// e.g. transforms `&m=a/b&s=c/d` into `&m=a/b/c`:
    ///
    /// # Examples
    ///
    /// ```
    /// # use ftml_uris::prelude::*;
    /// # use std::str::FromStr;
    /// let symbol_uri = SymbolUri::from_str("http://example.com?a=archive&p=path&m=some/module&s=symbol/name").unwrap();
    /// let as_module = symbol_uri.parent();
    /// assert_eq!(as_module.to_string(),"http://example.com?a=archive&p=path&m=some/module/symbol");
    /// ````
    #[must_use]
    pub fn parent(self) -> ModuleUri {
        if self.name.is_simple() {
            return self.module;
        }
        let mut ret = self.module;
        let mut steps = self.name.steps();
        let _ = steps.next_back();
        for seg in steps {
            // SAFETY: all segments are valid names
            ret = ret / &unsafe { seg.parse().unwrap_unchecked() };
        }
        ret
    }

    /// Internal parsing method used by URI parsing infrastructure.
    ///
    /// This method handles the common parsing logic for module URIs and
    /// URI types that extend module URIs (like symbol URIs).
    pub(super) fn pre_parse<R>(
        s: &str,
        uri_kind: UriKind,
        f: impl FnOnce(Self, std::str::Split<char>) -> Result<R, UriParseError>,
    ) -> Result<R, UriParseError> {
        ModuleUri::pre_parse(s, uri_kind, |module, mut split| {
            let Some(s) = split.next() else {
                return Err(UriParseError::MissingPartFor {
                    uri_kind,
                    part: UriComponentKind::s,
                });
            };
            s.strip_prefix(concatcp!(SymbolUri::SEPARATOR, "="))
                .map_or_else(
                    || {
                        Err(UriParseError::MissingPartFor {
                            uri_kind,
                            part: UriComponentKind::s,
                        })
                    },
                    |name| {
                        f(
                            Self {
                                module,
                                name: name.parse()?,
                            },
                            split,
                        )
                    },
                )
        })
    }

    pub(crate) fn iri_encode(&self) -> String {
        let mut s = self.module.iri_encode();
        s.push_str("&s=");
        crate::traits::iri_encode(self.name.as_ref(), &mut s);
        s
    }
}

impl FromStr for SymbolUri {
    type Err = UriParseError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::pre_parse(s, UriKind::Symbol, |u, mut split| {
            if split.next().is_some() {
                return Err(UriParseError::TooManyPartsFor {
                    uri_kind: UriKind::Symbol,
                });
            }
            Ok(u)
        })
    }
}

impl From<SymbolUri> for ModuleUri {
    #[inline]
    fn from(value: SymbolUri) -> Self {
        value.module
    }
}
impl From<SymbolUri> for PathUri {
    #[inline]
    fn from(value: SymbolUri) -> Self {
        value.module.path
    }
}
impl From<SymbolUri> for ArchiveUri {
    fn from(value: SymbolUri) -> Self {
        value.module.path.archive
    }
}
impl From<SymbolUri> for BaseUri {
    #[inline]
    fn from(value: SymbolUri) -> Self {
        value.module.path.archive.base
    }
}
impl FtmlUri for SymbolUri {
    fn url_encoded(&self) -> impl std::fmt::Display {
        struct Enc<'a>(&'a SymbolUri);
        impl std::fmt::Display for Enc<'_> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.module.url_encoded().fmt(f)?;
                f.write_str("%26")?;
                f.write_char(SymbolUri::SEPARATOR)?;
                f.write_str("%3D")?;
                urlencoding::Encoded(self.0.name.as_ref()).fmt(f)
            }
        }
        Enc(self)
    }
    #[inline]
    fn base(&self) -> &crate::BaseUri {
        &self.module.path.archive.base
    }

    #[inline]
    fn as_uri(&self) -> crate::UriRef<'_> {
        crate::UriRef::Symbol(self)
    }

    fn ancestors(self) -> impl Iterator<Item = crate::Uri> {
        let module = self.module.clone();
        match self.name.up() {
            None => either::Right(std::iter::once(self.into()).chain(module.ancestors())),
            Some(up) => {
                let parent =
                    Box::new(Self { module, name: up }.ancestors()) as Box<dyn Iterator<Item = _>>;
                either::Left(std::iter::once(self.into()).chain(parent))
            }
        }
    }

    fn could_be(maybe_uri: &str) -> bool {
        let Some((a, p)) = maybe_uri.rsplit_once('&') else {
            return false;
        };
        ModuleUri::could_be(a) && p.starts_with("s=") && !p.contains(['&', '?', '\\'])
    }

    #[cfg(feature = "rdf")]
    fn to_iri(&self) -> oxrdf::NamedNode {
        oxrdf::NamedNode::new(self.iri_encode()).expect("All illegal characters are replaced")
    }
}
impl PartialEq<str> for SymbolUri {
    fn eq(&self, other: &str) -> bool {
        let Some((p, m)) = other.rsplit_once("&s=") else {
            return false;
        };
        self.module == *p && *self.name.as_ref() == *m
    }
}
impl UriWithPath for SymbolUri {
    #[inline]
    fn path_uri(&self) -> &PathUri {
        &self.module.path
    }
}
impl UriWithArchive for SymbolUri {
    #[inline]
    fn archive_uri(&self) -> &ArchiveUri {
        &self.module.path.archive
    }
}

impl IsDomainUri for SymbolUri {
    #[inline]
    fn module_uri(&self) -> &ModuleUri {
        &self.module
    }
}

impl NamedUri for SymbolUri {
    #[inline]
    fn name(&self) -> &UriName {
        &self.name
    }
}

#[cfg(feature = "tantivy")]
impl tantivy::schema::document::ValueDeserialize for SymbolUri {
    fn deserialize<'de, D>(
        deserializer: D,
    ) -> Result<Self, tantivy::schema::document::DeserializeError>
    where
        D: tantivy::schema::document::ValueDeserializer<'de>,
    {
        deserializer
            .deserialize_string()?
            .parse()
            .map_err(|_| tantivy::schema::document::DeserializeError::custom("Invalid SymbolUri"))
    }
}

#[cfg(feature = "openmath")]
impl openmath::ser::AsOMS for SymbolUri {
    #[inline]
    fn cdbase(&self, current_cdbase: &str) -> Option<std::borrow::Cow<'_, str>> {
        if self.path_uri() == current_cdbase {
            None
        } else {
            Some(std::borrow::Cow::Owned(self.path_uri().to_string()))
        }
    }
    #[inline]
    fn cd(&self) -> impl std::fmt::Display {
        self.module.module_name()
    }
    #[inline]
    fn name(&self) -> impl std::fmt::Display {
        self.name()
    }
}
#[cfg(feature = "openmath")]
impl SymbolUri {
    pub fn is_om_attr<'o, I>(&self, attr: &'o openmath::Attr<I>, base: &str) -> Option<&'o I> {
        if attr.cdbase.as_ref().map_or_else(
            || *self.path_uri() == *base,
            |cdbase| *self.path_uri() == **cdbase,
        ) && *attr.cd == *self.module_name().as_ref()
            && *attr.name == *self.name().as_ref()
        {
            Some(&attr.value)
        } else {
            None
        }
    }
}

#[cfg(feature = "openmath")]
impl openmath::OMSerializable for SymbolUri {
    #[inline]
    fn as_openmath<'s, S: openmath::ser::OMSerializer<'s>>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Err> {
        use openmath::ser::AsOMS;
        self.as_oms().as_openmath(serializer)
    }
}

crate::tests! {
    symbol {
        tracing::info!("Size of SymbolUri: {}",std::mem::size_of::<SymbolUri>());
    };
    symbol_uri_parsing {
        use std::str::FromStr;
        // Valid module URIs
        let simple = SymbolUri::from_str("http://example.com?a=archive&m=module&s=symbol").expect("works");
        assert_eq!(simple.name.to_string(), "symbol");
        assert_eq!(simple.archive_id().to_string(), "archive");
        assert_eq!(simple.module_name().to_string(), "module");
        assert!(simple.path().is_none());

        let with_path = SymbolUri::from_str("http://example.com?a=archive&p=folder&m=math/algebra&s=group").expect("works");
        assert_eq!(with_path.name.to_string(), "group");
        assert_eq!(with_path.module_name().to_string(), "math/algebra");
        assert_eq!(with_path.path().expect("works").to_string(), "folder");

        // Invalid module URIs
        assert!(SymbolUri::from_str("http://example.com?a=archive").is_err());
        assert!(SymbolUri::from_str("http://example.com?a=archive&m=").is_err());
        assert!(SymbolUri::from_str("http://example.com?a=archive&m=a//b").is_err());
        assert!(SymbolUri::from_str("http://example.com?a=archive&m=foo&s=").is_err());
        assert!(SymbolUri::from_str("http://example.com?a=archive&m=foo&s=a//b").is_err());
    };
    symbol_uri_traits {
        use std::str::FromStr;
        use crate::{FtmlUri, UriWithArchive, UriWithPath, IsDomainUri};

        let symbol_uri = SymbolUri::from_str("http://example.com?a=math&p=textbooks&m=algebra/groups&s=cyclic").expect("works");

        // Test FtmlUri
        assert_eq!(symbol_uri.base().as_str(), "http://example.com");

        // Test UriWithArchive
        assert_eq!(symbol_uri.archive_id().to_string(), "math");
        assert_eq!(symbol_uri.archive_uri().to_string(), "http://example.com?a=math");

        // Test UriWithPath
        assert_eq!(symbol_uri.path().expect("works").to_string(), "textbooks");

        // Test IsContentUri
        assert_eq!(symbol_uri.module_name().to_string(), "algebra/groups");

        // Test conversions
        let path_uri: PathUri = symbol_uri.clone().into();
        assert_eq!(symbol_uri.path().expect("works").to_string(), "textbooks");

        let archive_uri: ArchiveUri = symbol_uri.clone().into();
        assert_eq!(archive_uri.id.to_string(), "math");

        let base_uri: BaseUri = symbol_uri.into();
        assert_eq!(base_uri.as_str(), "http://example.com");
    };
    symbol_uri_display {
        use std::str::FromStr;
        let symbol_uri = SymbolUri::from_str("http://example.com?a=archive&p=path&m=module&s=symbol").expect("works");
        let expected = "http://example.com?a=archive&p=path&m=module&s=symbol";
        assert_eq!(symbol_uri.to_string(), expected);

        let no_path = SymbolUri::from_str("http://example.com?a=archive&m=module&s=symbol").expect("works");
        let expected_no_path = "http://example.com?a=archive&m=module&s=symbol";
        assert_eq!(no_path.to_string(), expected_no_path);
    }
}
