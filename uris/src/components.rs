/*! Utilities for dealing with destructured [`Uri`] components individually.
 *
 * The primary use case is routing when treating a [`Uri`] like a url. In that case, chances are we
 * primarily have access to the individual components, for example in a
 * [leptos](https://docs.rs/leptos) server function, or some Map giving access to the url parameters;
 * e.g. when using [axum](https://docs.rs/axum).
 *
 * In short: The helpers in this module allow for converting between [`Uri`]s and
 * e.g. a tuple <code>a:[Option]<[ArchiveId]>,p:[Option]<[String]>,d:[Option]<[String]>,l:[Option]<[Language]>,m:[Option]<[String]>,...</code>
 *
 * The [`compfun`](crate::compfun!) macro can be used to conveniently declare a new *function* that takes such parameters,
 * [`UriComponentTuple`], [`DocumentUriComponentTuple`] and [`SymbolUriComponentTuple`] represent
 * such tuples in a structured way, and [`UriComponents`], [`DocumentUriComponents`] and [`SymbolUriComponents`]
 * represent them "checked" and enumed by coherence (e.g. `m` and `d` components are mutually exclusive).
 * The later all have [`parse`](UriComponents::parse) methods for actually converting them to a [`Uri`].
 *
 * See [`UriComponentTuple`] for an example.
 */

use std::str::FromStr;

use arrayvec::ArrayVec;
use strum::IntoDiscriminant;

use crate::{
    ArchiveId, ArchiveUri, DocumentElementUri, DocumentUri, FtmlUri, Language, ModuleUri,
    SymbolUri, Uri, UriComponentKind, UriKind, UriName, UriPath,
    errors::{SegmentParseError, UriParseError},
};

#[cfg(feature = "utoipa")]
mod utoipa_impl {
    use crate::{
        ArchiveId, ArchiveUri, DocumentElementUri, DocumentUri, Language, LeafUri, ModuleUri,
        NarrativeUri, PathUri, SimpleUriName, SymbolUri, Uri, UriComponentKind, UriName, UriPath,
        components::ComponentError,
    };

    #[cfg_attr(feature = "serde", derive(serde::Deserialize))]
    #[cfg_attr(feature = "serde-lite", derive(serde_lite::Deserialize))]
    #[derive(Clone, Hash, PartialEq, Eq, utoipa::ToSchema, utoipa::IntoParams)]
    pub struct UriParameters {
        /// The full URI
        uri: Option<Uri>,
        /// The file path of a document's source file relative to the containing archive's source directory
        rp: Option<String>,
        /// The ID of the containing archive
        a: Option<ArchiveId>,
        /// The relative path of the containing archive's subdirectory
        p: Option<UriPath>,
        /// The name of a module
        m: Option<UriName>,
        /// The name of a symbol
        s: Option<UriName>,
        /// The name of a document
        d: Option<SimpleUriName>,
        /// The language of a document
        l: Option<Language>,
        /// The name of a (narrative) document element
        e: Option<UriName>,
    }
    macro_rules! forbidden {
        ($kind:ident $($f:ident),*) => {{
            let mut ret = arrayvec::ArrayVec::<UriComponentKind, 8>::new();
            $(
                if $f.is_some() { ret.push(UriComponentKind::$f); }
            )*
            if !ret.is_empty() { return Err(ComponentError::InvalidComponents(crate::UriKind::$kind,super::InvalidComponents(ret)).into()) }
        }}
    }
    macro_rules! need {
        ($kind:ident $r:ident) => {{
            if let Some($r) = $r {
                $r
            } else {
                return Err(ComponentError::MissingComponents(
                    crate::UriKind::$kind,
                    UriComponentKind::$r,
                ));
            }
        }};
    }
    impl UriParameters {
        /// #### Errors
        pub fn get(
            self,
            get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
        ) -> Result<Uri, super::ComponentError> {
            let Self {
                uri,
                a,
                rp,
                p,
                d,
                l,
                e,
                m,
                s,
            } = self;
            if let Some(uri) = uri {
                forbidden!(Archive a,p,d,l,e,m,s);
                return Ok(uri);
            }
            let a = need!(Archive a);
            if let Some(rp) = rp {
                forbidden!(Document p,d,l,e,m,s);
                return get(&a).map_or(Err(ComponentError::UnknownArchive(a)), |a| {
                    DocumentUri::from_archive_relpath(a, &rp)
                        .map(Into::into)
                        .map_err(Into::into)
                });
            }
            let a = get(&a).ok_or(ComponentError::UnknownArchive(a))?;
            let p = PathUri {
                archive: a,
                path: p,
            };
            if let Some(m) = m {
                forbidden!(Module d,l,e);
                let m = ModuleUri { path: p, name: m };
                Ok(if let Some(s) = s {
                    SymbolUri { module: m, name: s }.into()
                } else {
                    m.into()
                })
            } else if let Some(d) = d {
                forbidden!(Document s);
                let l = need!(Document l);
                let d = DocumentUri {
                    path: p,
                    name: d,
                    language: l,
                };
                Ok(if let Some(e) = e {
                    DocumentElementUri {
                        document: d,
                        name: e,
                    }
                    .into()
                } else {
                    d.into()
                })
            } else {
                forbidden!(Path l,e,s);
                Ok(if p.path.is_none() {
                    p.archive.into()
                } else {
                    p.into()
                })
            }
        }
    }

    #[cfg_attr(feature = "serde", derive(serde::Deserialize))]
    #[cfg_attr(feature = "serde-lite", derive(serde_lite::Deserialize))]
    #[derive(Clone, Hash, PartialEq, Eq, utoipa::ToSchema, utoipa::IntoParams)]
    #[into_params(style=Form,parameter_in = Query)]
    /// The `[DocumentUri]` of the Document. Exactly one of the following must be provided:
    /// - The full `uri` and none of the other parameters,
    /// - The `a` and `rp` parameters and none of the others,
    /// - The `a`, `d` and `l` parameters (and optionally the `p` parameter) and none of the other.
    pub struct DocumentUriParameters {
        //#[param(inline)]
        /// The full URI
        uri: Option<DocumentUri>,
        //#[param(inline)]
        /// The ID of the containing archive
        a: Option<ArchiveId>,
        /// The file path of the document's source file relative to the containing archive's source directory
        rp: Option<String>,
        //#[param(inline)]
        /// The relative path of the containing archive's subdirectory
        p: Option<UriPath>,
        //#[param(inline)]
        /// The name of the document
        d: Option<SimpleUriName>,
        //#[param(inline)]
        /// The language of the document
        l: Option<Language>,
    }

    impl DocumentUriParameters {
        /// #### Errors
        pub fn get(
            self,
            get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
        ) -> Result<DocumentUri, super::ComponentError> {
            let Self {
                uri,
                a,
                rp,
                p,
                d,
                l,
            } = self;
            if let Some(uri) = uri {
                forbidden!(Archive a,p,d,l);
                return Ok(uri);
            }
            let a = need!(Archive a);
            if let Some(rp) = rp {
                forbidden!(Document p,d,l);
                return get(&a).map_or(Err(ComponentError::UnknownArchive(a)), |a| {
                    DocumentUri::from_archive_relpath(a, &rp).map_err(Into::into)
                });
            }
            let a = get(&a).ok_or(ComponentError::UnknownArchive(a))?;
            let p = PathUri {
                archive: a,
                path: p,
            };
            let d = need!(Document d);
            let l = need!(Document l);
            Ok(DocumentUri {
                path: p,
                language: l,
                name: d,
            })
        }
    }

    #[cfg_attr(feature = "serde", derive(serde::Deserialize))]
    #[cfg_attr(feature = "serde-lite", derive(serde_lite::Deserialize))]
    #[derive(Clone, Hash, PartialEq, Eq, utoipa::ToSchema, utoipa::IntoParams)]
    #[into_params(style=Form,parameter_in = Query)]
    /// The `[ModuleUri]` of the Module. Exactly one of the following must be provided:
    /// - The full `uri` and none of the other parameters,
    /// - The `a` and `m` parameters (and optionally the `p` parameter) and no `uri` parameter.
    pub struct ModuleUriParameters {
        //#[param(inline)]
        /// The full URI
        uri: Option<ModuleUri>,
        //#[param(inline)]
        /// The ID of the containing archive
        a: Option<ArchiveId>,
        //#[param(inline)]
        /// The relative path of the containing archive's subdirectory
        p: Option<UriPath>,
        //#[param(inline)]
        /// The name of the module
        m: Option<UriName>,
    }

    impl ModuleUriParameters {
        /// #### Errors
        pub fn get(
            self,
            get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
        ) -> Result<ModuleUri, super::ComponentError> {
            let Self { uri, a, p, m } = self;
            if let Some(uri) = uri {
                forbidden!(Archive a,p,m);
                return Ok(uri);
            }
            let a = need!(Archive a);
            let a = get(&a).ok_or(ComponentError::UnknownArchive(a))?;
            let p = PathUri {
                archive: a,
                path: p,
            };
            let m = need!(Module m);
            Ok(ModuleUri { path: p, name: m })
        }
    }

    #[cfg_attr(feature = "serde", derive(serde::Deserialize))]
    #[cfg_attr(feature = "serde-lite", derive(serde_lite::Deserialize))]
    #[derive(Clone, Hash, PartialEq, Eq, utoipa::ToSchema, utoipa::IntoParams)]
    #[into_params(style=Form,parameter_in = Query)]
    /// A `[SymbolUri]`. Exactly one of the following must be provided:
    /// - The full `uri` and none of the other parameters,
    /// - The `a`, `m` and `s` parameters (and optionally the `p` parameter) and no `uri` parameter.
    pub struct SymbolUriParameters {
        //#[param(inline)]
        /// The full URI
        uri: Option<SymbolUri>,
        //#[param(inline)]
        /// The ID of the containing archive
        a: Option<ArchiveId>,
        //#[param(inline)]
        /// The relative path of the containing archive's subdirectory
        p: Option<UriPath>,
        //#[param(inline)]
        /// The name of the module
        m: Option<UriName>,
        //#[param(inline)]
        /// The name of the symbol
        s: Option<UriName>,
    }

    impl SymbolUriParameters {
        /// #### Errors
        pub fn get(
            self,
            get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
        ) -> Result<SymbolUri, super::ComponentError> {
            let Self { uri, a, p, m, s } = self;
            if let Some(uri) = uri {
                forbidden!(Symbol a,p,m,s);
                return Ok(uri);
            }
            let a = need!(Symbol a);
            let a = get(&a).ok_or(ComponentError::UnknownArchive(a))?;
            let p = PathUri {
                archive: a,
                path: p,
            };
            let m = need!(Symbol m);
            let name = need!(Symbol s);
            Ok(SymbolUri {
                module: ModuleUri { path: p, name: m },
                name,
            })
        }
    }

    #[cfg_attr(feature = "serde", derive(serde::Deserialize))]
    #[cfg_attr(feature = "serde-lite", derive(serde_lite::Deserialize))]
    #[derive(Clone, Hash, PartialEq, Eq, utoipa::ToSchema, utoipa::IntoParams)]
    #[into_params(style=Form,parameter_in = Query)]
    /// A `[SymbolUri]` or `[DocumentElementUri]`. Exactly one of the following must be provided:
    /// - The full `uri` and none of the other parameters,
    /// - The `a`, `m` and `s` parameters (and optionally the `p` parameter) and none of the remaining parameters.
    /// - The `a`, `d`, `l` and `e` parameters (and optionally the `p` parameter) and none of the remaining parameters.
    pub struct LeafUriParameters {
        //#[param(inline)]
        /// The full URI
        uri: Option<LeafUri>,
        //#[param(inline)]
        /// The ID of the containing archive
        a: Option<ArchiveId>,
        //#[param(inline)]
        /// The relative path of the containing archive's subdirectory
        p: Option<UriPath>,
        //#[param(inline)]
        /// The name of the module
        m: Option<UriName>,
        //#[param(inline)]
        /// The name of the symbol
        s: Option<UriName>,
        //#[param(inline)]
        /// The name of the document
        d: Option<SimpleUriName>,
        //#[param(inline)]
        /// The language of the document
        l: Option<Language>,
        //#[param(inline)]
        /// The name of the document element
        e: Option<UriName>,
    }

    impl LeafUriParameters {
        /// #### Errors
        #[allow(clippy::many_single_char_names)]
        pub fn get(
            self,
            get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
        ) -> Result<LeafUri, super::ComponentError> {
            let Self {
                uri,
                a,
                p,
                m,
                s,
                d,
                l,
                e,
            } = self;
            if let Some(uri) = uri {
                forbidden!(Symbol a,p,m,s,d,l,e);
                return Ok(uri);
            }
            let a = need!(Symbol a);
            let a = get(&a).ok_or(ComponentError::UnknownArchive(a))?;
            let p = PathUri {
                archive: a,
                path: p,
            };
            if let Some(m) = m {
                let name = need!(Symbol s);
                forbidden!(Symbol d,l,e);
                return Ok(SymbolUri {
                    module: ModuleUri { path: p, name: m },
                    name,
                }
                .into());
            }
            let d = need!(DocumentElement d);
            let l = need!(DocumentElement l);
            let e = need!(DocumentElement e);
            forbidden!(DocumentElement s);
            Ok(DocumentElementUri {
                document: DocumentUri {
                    path: p,
                    name: d,
                    language: l,
                },
                name: e,
            }
            .into())
        }
    }

    #[cfg_attr(feature = "serde", derive(serde::Deserialize))]
    #[cfg_attr(feature = "serde-lite", derive(serde_lite::Deserialize))]
    #[derive(Clone, Hash, PartialEq, Eq, utoipa::ToSchema, utoipa::IntoParams)]
    #[into_params(style=Form,parameter_in = Query)]
    /// The `[NarrativeUri]` of some Element. Exactly one of the following must be provided:
    /// - The full `uri` and none of the other parameters,
    /// - The `a` and `rp` parameters and none of the others,
    /// - The `a`, `d` and `l` parameters (and optionally the `p` parameter), and optionally the `e` parameter, and none of the others.
    pub struct NarrativeUriParameters {
        //#[param(inline)]
        /// The full URI
        uri: Option<NarrativeUri>,
        //#[param(inline)]
        /// The ID of the containing archive
        a: Option<ArchiveId>,
        /// The file path of the document's source file relative to the containing archive's source directory
        rp: Option<String>,
        //#[param(inline)]
        /// The relative path of the containing archive's subdirectory
        p: Option<UriPath>,
        //#[param(inline)]
        /// The name of the document
        d: Option<SimpleUriName>,
        //#[param(inline)]
        /// The language of the document
        l: Option<Language>,
        //#[param(inline)]
        /// The name of the document element
        e: Option<UriName>,
    }

    impl NarrativeUriParameters {
        /// #### Errors
        #[allow(clippy::many_single_char_names)]
        pub fn get(
            self,
            get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
        ) -> Result<NarrativeUri, super::ComponentError> {
            let Self {
                uri,
                a,
                rp,
                p,
                d,
                l,
                e,
            } = self;
            if let Some(uri) = uri {
                forbidden!(Archive a,p,d,l,e);
                return Ok(uri);
            }
            let a = need!(Archive a);
            if let Some(rp) = rp {
                forbidden!(Document p,d,l,e);
                return get(&a).map_or(Err(ComponentError::UnknownArchive(a)), |a| {
                    DocumentUri::from_archive_relpath(a, &rp)
                        .map(Into::into)
                        .map_err(Into::into)
                });
            }
            let a = get(&a).ok_or(ComponentError::UnknownArchive(a))?;
            let p = PathUri {
                archive: a,
                path: p,
            };
            let d = need!(Document d);
            let l = need!(Document l);
            let document = DocumentUri {
                path: p,
                language: l,
                name: d,
            };
            Ok(if let Some(name) = e {
                DocumentElementUri { name, document }.into()
            } else {
                document.into()
            })
        }
    }
}
#[cfg(feature = "utoipa")]
pub use utoipa_impl::*;

/** Allows for conveniently declaring a new function that takes [`UriComponentTuple`]s, [`DocumentUriComponentTuple`]s
 * or [`SymbolUriComponentTuple`]s as individual arguments. This is especially useful for declaring e.g.
 * [leptos](https://docs.rs/leptos) server functions.
 *
 * Syntax:
 * - <code>[compfun!](crate::compfun!)(fn name(compname:[Uri],...) {...});</code>, or
 * - <code>[compfun!](crate::compfun!)(fn name(compname:[DocumentUri],...) {...});</code>, or
 * - <code>[compfun!](crate::compfun!)(fn name(compname:[SymbolUri],...) {...});</code>
 *
 * (...for arbitrary values of `name` and `compname`, with arbitrary additional arguments, return types,visibility
 * modifiers and metadata).
 *
 * In the function body, a variable `compname` will then be defined and have type
 * <code>[Result]<([UriComponents] or [DocumentUriComponents] or [SymbolUriComponents]),[ComponentError]></code>,
 * depending on whether [`Uri`] or [`DocumentUri`] or [`SymbolUri`] was used.
 *
 * # Examples
 *
 * ```
 * # #[cfg(feature="leptos")]
 * # {
 * # use ftml_uris::prelude::*;
 * # use ftml_uris::components::*;
 * # use ftml_uris::compfun;
 * # use server_fn_macro_default::server;
 * # use std::str::FromStr;
 * # fn do_something(_:Uri) {}
 * # fn do_something_else(_:Uri) {}
 * # #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
 * # pub struct MyError;
 * # impl server_fn::error::FromServerFnError for MyError {
 * #     type Encoder = server_fn::codec::JsonEncoding;
 * #     fn from_server_fn_error(value: server_fn::error::ServerFnErrorErr) -> Self {
 * #         todo!()
 * #     }
 * # }
 * # impl From<ComponentError> for MyError {
 * #     fn from(_: ComponentError) -> Self {
 * #         Self
 * #     }
 * # }
 * fn get_archive_uri(id: &ArchiveId) -> Option<ArchiveUri> {
 *   // append this server's base URI:
 *   Some(BaseUri::from_str("http://this.server").unwrap() & id.clone())
 * }
 * compfun!{
 * #[server]
 * pub async fn get_any(uri:Uri,expensive:bool) -> Result<String,MyError> {
 *     let uri: UriComponents = uri?;
 *     let actual_uri: Uri = uri.parse(get_archive_uri)?;
 *     if expensive { do_something(actual_uri)} else {dom_something_else(actual_uri)}
 * }}
 * # }
 * ```
 *
 *
 **/
#[macro_export]
macro_rules! compfun {
    ($(#[$meta:meta])* $vis:vis async fn $ident:ident($components:ident:Uri$(,$arg:ident:$argtp:ty)*) $(-> $ret:ty)? {$($body:tt)*}) => {
        $(#[$meta])*
        #[allow(clippy::too_many_arguments)]
        $vis async fn $ident(
            uri:Option<$crate::Uri>,
            rp:Option<std::string::String>,
            a:Option<$crate::ArchiveId>,
            p:Option<std::string::String>,
            d:Option<std::string::String>,
            m:Option<std::string::String>,
            l:Option<$crate::Language>,
            e:Option<std::string::String>,
            s:Option<std::string::String>
            $(,$arg:$argtp)?
        ) $(-> $ret)? {
            let _comps = $crate::components::UriComponentTuple {
                uri,rp,a,p,d,m,l,e,s
            };
            let $components = $crate::components::UriComponents::<String>::try_from(_comps);
            $($body)*
        }
    };

    (!! $(#[$meta:meta])* $vis:vis async fn $ident:ident(&$self:ident,$components:ident:Uri$(,$arg:ident:$argtp:ty)*) $(-> $ret:ty)? {$($body:tt)*}) => {
        $(#[$meta])*
        #[allow(clippy::too_many_arguments)]
        $vis async fn $ident(&$self,
            uri:Option<$crate::Uri>,
            rp:Option<std::string::String>,
            a:Option<$crate::ArchiveId>,
            p:Option<std::string::String>,
            d:Option<std::string::String>,
            m:Option<std::string::String>,
            l:Option<$crate::Language>,
            e:Option<std::string::String>,
            s:Option<std::string::String>
            $(,$arg:$argtp)?
        ) $(-> $ret)? {
            let $components = $crate::components::UriComponentTuple {
                uri,rp,a,p,d,m,l,e,s
            };
            $($body)*
        }
    };

    (!! $(#[$meta:meta])* $vis:vis fn $ident:ident(&$self:ident,$components:ident:Uri$(,$arg:ident:$argtp:ty)*) $(-> $ret:ty)? {$($body:tt)*}) => {
        $(#[$meta])*
        #[allow(clippy::too_many_arguments)]
        $vis fn $ident(&$self,
            uri:Option<$crate::Uri>,
            rp:Option<std::string::String>,
            a:Option<$crate::ArchiveId>,
            p:Option<std::string::String>,
            d:Option<std::string::String>,
            m:Option<std::string::String>,
            l:Option<$crate::Language>,
            e:Option<std::string::String>,
            s:Option<std::string::String>
            $(,$arg:$argtp)?
        ) $(-> $ret)? {
            let $components = $crate::components::UriComponentTuple {
                uri,rp,a,p,d,m,l,e,s
            };
            $($body)*
        }
    };

    (!! $(#[$meta:meta])* $vis:vis fn $ident:ident(&$self:ident,$components:ident:SymbolUri $(,$arg:ident:$argtp:ty)*) $(-> $ret:ty)? {$($body:tt)*}) => {
        $(#[$meta])*
        #[allow(clippy::too_many_arguments)]
        $vis fn $ident(&$self,
            uri:Option<$crate::SymbolUri>,
            a:Option<$crate::ArchiveId>,
            p:Option<std::string::String>,
            m:Option<std::string::String>,
            s:Option<std::string::String>
            $(,$arg:$argtp)?
        ) $(-> $ret)? {
            let $components = $crate::components::SymbolUriComponentTuple {
                uri,a,p,m,s
            };
            $($body)*
        }
    };

    ($(#[$meta:meta])* $vis:vis fn $ident:ident($components:ident:Uri$(,$arg:ident:$argtp:ty)*) $(-> $ret:ty)? {$($body:tt)*}) => {
        $(#[$meta])*
        #[allow(clippy::too_many_arguments)]
        $vis fn $ident(
            uri:Option<$crate::Uri>,
            rp:Option<std::string::String>,
            a:Option<$crate::ArchiveId>,
            p:Option<std::string::String>,
            d:Option<std::string::String>,
            m:Option<std::string::String>,
            l:Option<$crate::Language>,
            e:Option<std::string::String>,
            s:Option<std::string::String>
            $(,$arg:$argtp)?
        ) $(-> $ret)? {
            let _comps = $crate::components::UriComponentTuple {
                uri,rp,a,p,d,m,l,e,s
            };
            let $components = $crate::components::UriComponents::<String>::try_from(_comps);
            $($body)*
        }
    };


    ($(#[$meta:meta])* $vis:vis async fn $ident:ident($components:ident:DocumentUri $(,$arg:ident:$argtp:ty)*) $(-> $ret:ty)? {$($body:tt)*}) => {
        $(#[$meta])*
        #[allow(clippy::too_many_arguments)]
        $vis async fn $ident(
            uri:Option<$crate::DocumentUri>,
            rp:Option<std::string::String>,
            a:Option<$crate::ArchiveId>,
            p:Option<std::string::String>,
            d:Option<std::string::String>,
            l:Option<$crate::Language>
            $(,$arg:$argtp)?
        ) $(-> $ret)? {
            let _comps = $crate::components::DocumentUriComponentTuple {
                uri,rp,a,p,d,l
            };
            let $components = $crate::components::DocumentUriComponents::<String>::try_from(_comps);
            $($body)*
        }
    };

    ($(#[$meta:meta])* $vis:vis fn $ident:ident($components:ident:DocumentUri $(,$arg:ident:$argtp:ty)*) $(-> $ret:ty)? {$($body:tt)*}) => {
        $(#[$meta])*
        #[allow(clippy::too_many_arguments)]
        $vis fn $ident(
            uri:Option<$crate::DocumentUri>,
            rp:Option<std::string::String>,
            a:Option<$crate::ArchiveId>,
            p:Option<std::string::String>,
            d:Option<std::string::String>,
            l:Option<$crate::Language>
            $(,$arg:$argtp)?
        ) $(-> $ret)? {
            let _comps = $crate::components::DocumentUriComponentTuple {
                uri,rp,a,p,d,l
            };
            let $components = $crate::components::DocumentUriComponents::<String>::try_from(_comps);
            $($body)*
        }
    };

    ($(#[$meta:meta])* $vis:vis async fn $ident:ident($components:ident:SymbolUri $(,$arg:ident:$argtp:ty)*) $(-> $ret:ty)? {$($body:tt)*}) => {
        $(#[$meta])*
        #[allow(clippy::too_many_arguments)]
        $vis async fn $ident(
            uri:Option<$crate::SymbolUri>,
            a:Option<$crate::ArchiveId>,
            p:Option<std::string::String>,
            m:Option<std::string::String>,
            s:Option<std::string::String>
            $(,$arg:$argtp)?
        ) $(-> $ret)? {
            let _comps = $crate::components::SymbolUriComponentTuple {
                uri,a,p,m,s
            };
            let $components = $crate::components::SymbolUriComponents::<String>::try_from(_comps);
            $($body)*
        }
    };

    ($(#[$meta:meta])* $vis:vis fn $ident:ident($components:ident:SymbolUri $(,$arg:ident:$argtp:ty)*) $(-> $ret:ty)? {$($body:tt)*}) => {
        $(#[$meta])*
        #[allow(clippy::too_many_arguments)]
        $vis fn $ident(
            uri:Option<$crate::SymbolUri>,
            a:Option<$crate::ArchiveId>,
            p:Option<std::string::String>,
            m:Option<std::string::String>,
            s:Option<std::string::String>
            $(,$arg:$argtp)?
        ) $(-> $ret)? {
            let _comps = $crate::components::SymbolUriComponentTuple {
                uri,a,p,m,s
            };
            let $components = $crate::components::SymbolUriComponents::<String>::try_from(_comps);
            $($body)*
        }
    };
}

#[derive(Debug, Clone, thiserror::Error)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(
    feature = "serde-lite",
    derive(serde_lite::Serialize, serde_lite::Deserialize)
)]
pub enum ComponentError {
    #[error("no valid combination of components for a uri")]
    NoValidCombination,
    #[error("missing component {1} for {0}")]
    MissingComponents(UriKind, UriComponentKind),
    #[error("invalid components for {0}: {1:?}")]
    InvalidComponents(UriKind, InvalidComponents),
    #[error("{0}")]
    Parse(#[from] UriParseError),
    #[error("No archive {0} known")]
    UnknownArchive(ArchiveId),
}

#[derive(Debug, Clone, thiserror::Error)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct InvalidComponents(pub ArrayVec<UriComponentKind, 8>);
impl std::fmt::Display for InvalidComponents {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut ls = f.debug_list();
        for elem in &self.0 {
            ls.entry(elem);
        }
        ls.finish()
    }
}

#[cfg(feature = "serde-lite")]
impl serde_lite::Serialize for InvalidComponents {
    fn serialize(&self) -> Result<serde_lite::Intermediate, serde_lite::Error> {
        let mut v = Vec::with_capacity(self.0.len());
        for elem in &self.0 {
            v.push(elem.serialize()?);
        }
        Ok(serde_lite::Intermediate::Array(v))
    }
}
#[cfg(feature = "serde-lite")]
impl serde_lite::Deserialize for InvalidComponents {
    fn deserialize(val: &serde_lite::Intermediate) -> Result<Self, serde_lite::Error>
    where
        Self: Sized,
    {
        let mut av = ArrayVec::new();
        match val {
            serde_lite::Intermediate::Array(v) => {
                for elem in v {
                    av.push(UriComponentKind::deserialize(elem)?);
                }
            }
            _ => {
                return Err(serde_lite::Error::custom_static(
                    "not a valid components sequence",
                ));
            }
        }
        Ok(Self(av))
    }
}

impl From<SegmentParseError> for ComponentError {
    #[inline]
    fn from(value: SegmentParseError) -> Self {
        Self::Parse(value.into())
    }
}
impl From<strum::ParseError> for ComponentError {
    #[inline]
    fn from(_: strum::ParseError) -> Self {
        Self::Parse(UriParseError::InvalidLanguage)
    }
}

pub type UriComponentFun<S, R> = fn(
    Option<Uri>,
    Option<S>,
    Option<ArchiveId>,
    Option<S>,
    Option<S>,
    Option<S>,
    Option<Language>,
    Option<S>,
    Option<S>,
) -> R;

pub type UriComponentFun1<S, T, R> = fn(
    Option<Uri>,
    Option<S>,
    Option<ArchiveId>,
    Option<S>,
    Option<S>,
    Option<S>,
    Option<Language>,
    Option<S>,
    Option<S>,
    T,
) -> R;

pub type UriComponentFun2<S, T1, T2, R> = fn(
    Option<Uri>,
    Option<S>,
    Option<ArchiveId>,
    Option<S>,
    Option<S>,
    Option<S>,
    Option<Language>,
    Option<S>,
    Option<S>,
    T1,
    T2,
) -> R;

pub type UriComponentFun3<S, T1, T2, T3, R> = fn(
    Option<Uri>,
    Option<S>,
    Option<ArchiveId>,
    Option<S>,
    Option<S>,
    Option<S>,
    Option<Language>,
    Option<S>,
    Option<S>,
    T1,
    T2,
    T3,
) -> R;

#[derive(Clone, Hash, PartialEq, Eq)]
#[impl_tools::autoimpl(Default)]
pub struct UriComponentTuple<S: AsRef<str> = String> {
    pub uri: Option<Uri>,
    pub rp: Option<S>,
    pub a: Option<ArchiveId>,
    pub p: Option<S>,
    pub m: Option<S>,
    pub d: Option<S>,
    pub l: Option<Language>,
    pub s: Option<S>,
    pub e: Option<S>,
}
impl<S: AsRef<str>> UriComponentTuple<S> {
    pub fn as_query(&self) -> impl std::fmt::Display {
        struct QueryPart<'s, S: AsRef<str>>(&'s UriComponentTuple<S>);
        impl<S: AsRef<str>> std::fmt::Display for QueryPart<'_, S> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                if let Some(uri) = &self.0.uri {
                    return write!(f, "?uri={}", uri.url_encoded());
                }
                if let Some(a) = &self.0.a {
                    write!(f, "?a={}", urlencoding::Encoded(a.as_ref()))?;
                } else {
                    return Err(std::fmt::Error);
                }

                macro_rules! fmt {
                    ($id:ident) => {
                        if let Some($id) = &self.0.$id {
                            write!(
                                f,
                                concat!("&", stringify!($id), "={}"),
                                urlencoding::Encoded($id.as_ref())
                            )?;
                        }
                    };
                }
                fmt!(rp);
                fmt!(p);
                fmt!(m);
                fmt!(d);
                if let Some(l) = self.0.l {
                    write!(f, "&l={l}")?;
                }
                fmt!(s);
                fmt!(e);
                Ok(())
            }
        }

        QueryPart(self)
    }

    #[inline]
    pub fn apply<R>(self, f: UriComponentFun<S, R>) -> R {
        f(
            self.uri, self.rp, self.a, self.p, self.d, self.m, self.l, self.e, self.s,
        )
    }
    #[inline]
    pub fn apply1<T, R>(self, f: UriComponentFun1<S, T, R>, a: T) -> R {
        f(
            self.uri, self.rp, self.a, self.p, self.d, self.m, self.l, self.e, self.s, a,
        )
    }
    #[inline]
    pub fn apply2<T1, T2, R>(self, f: UriComponentFun2<S, T1, T2, R>, a: T1, b: T2) -> R {
        f(
            self.uri, self.rp, self.a, self.p, self.d, self.m, self.l, self.e, self.s, a, b,
        )
    }
    #[inline]
    pub fn apply3<T1, T2, T3, R>(
        self,
        f: UriComponentFun3<S, T1, T2, T3, R>,
        a: T1,
        b: T2,
        c: T3,
    ) -> R {
        f(
            self.uri, self.rp, self.a, self.p, self.d, self.m, self.l, self.e, self.s, a, b, c,
        )
    }
}

impl From<Uri> for UriComponentTuple {
    fn from(value: Uri) -> Self {
        Self {
            uri: Some(value),
            ..Self::default()
        }
    }
}

#[derive(Clone)]
pub enum UriComponents<S: AsRef<str> = String> {
    Full(Uri),
    RelPath {
        a: ArchiveId,
        rp: S,
    },
    ArchiveComponents {
        a: ArchiveId,
    },
    PathComponents {
        a: ArchiveId,
        p: S,
    },
    DocumentComponents {
        a: ArchiveId,
        p: Option<S>,
        l: Language,
        d: S,
    },
    ElementComponents {
        a: ArchiveId,
        p: Option<S>,
        l: Language,
        d: S,
        e: S,
    },
    ModuleComponents {
        a: ArchiveId,
        p: Option<S>,
        m: S,
    },
    SymbolComponents {
        a: ArchiveId,
        p: Option<S>,
        m: S,
        s: S,
    },
}
impl From<UriComponents<&str>> for UriComponents<String> {
    fn from(value: UriComponents<&str>) -> Self {
        match value {
            UriComponents::Full(u) => Self::Full(u),
            UriComponents::RelPath { a, rp } => Self::RelPath {
                a,
                rp: rp.to_string(),
            },
            UriComponents::ArchiveComponents { a } => Self::ArchiveComponents { a },
            UriComponents::PathComponents { a, p } => Self::PathComponents {
                a,
                p: p.to_string(),
            },
            UriComponents::DocumentComponents { a, p, l, d } => Self::DocumentComponents {
                a,
                p: p.map(ToString::to_string),
                l,
                d: d.to_string(),
            },
            UriComponents::ElementComponents { a, p, l, d, e } => Self::ElementComponents {
                a,
                p: p.map(ToString::to_string),
                l,
                d: d.to_string(),
                e: e.to_string(),
            },
            UriComponents::ModuleComponents { a, p, m } => Self::ModuleComponents {
                a,
                p: p.map(ToString::to_string),
                m: m.to_string(),
            },
            UriComponents::SymbolComponents { a, p, m, s } => Self::SymbolComponents {
                a,
                p: p.map(ToString::to_string),
                m: m.to_string(),
                s: s.to_string(),
            },
        }
    }
}
impl<S1: AsRef<str>, S2: AsRef<str> + Into<S1>> From<UriComponents<S2>> for UriComponentTuple<S1> {
    fn from(value: UriComponents<S2>) -> Self {
        match value {
            UriComponents::Full(uri) => Self {
                uri: Some(uri),
                ..Self::default()
            },
            UriComponents::RelPath { a, rp } => Self {
                a: Some(a),
                rp: Some(rp.into()),
                ..Self::default()
            },
            UriComponents::ArchiveComponents { a } => Self {
                a: Some(a),
                ..Self::default()
            },
            UriComponents::PathComponents { a, p } => Self {
                a: Some(a),
                p: Some(p.into()),
                ..Self::default()
            },
            UriComponents::DocumentComponents { a, p, l, d } => Self {
                a: Some(a),
                p: p.map(Into::into),
                l: Some(l),
                d: Some(d.into()),
                ..Self::default()
            },
            UriComponents::ElementComponents { a, p, l, d, e } => Self {
                a: Some(a),
                p: p.map(Into::into),
                l: Some(l),
                d: Some(d.into()),
                e: Some(e.into()),
                ..Self::default()
            },
            UriComponents::ModuleComponents { a, p, m } => Self {
                a: Some(a),
                p: p.map(Into::into),
                m: Some(m.into()),
                ..Self::default()
            },
            UriComponents::SymbolComponents { a, p, m, s } => Self {
                a: Some(a),
                p: p.map(Into::into),
                m: Some(m.into()),
                s: Some(s.into()),
                ..Self::default()
            },
        }
    }
}

macro_rules! forbidden {
    ($value:ident => $kind:expr;$($f:ident),*) => {{
        let mut ret = ArrayVec::<UriComponentKind, 8>::new();
        $(
            if $value.$f.is_some() { ret.push(UriComponentKind::$f); }
        )?
    if !ret.is_empty() { return Err(ComponentError::InvalidComponents($kind,InvalidComponents(ret))) }
    }}
}
macro_rules! missing {
    ($name:ident:$r:ident) => {
        return Err(ComponentError::MissingComponents(
            UriKind::$name,
            UriComponentKind::$r,
        ))
    };
    (>$e:expr;$r:ident) => {
        return Err(ComponentError::MissingComponents($e, UriComponentKind::$r))
    };
}

impl<S1: AsRef<str>, S2: AsRef<str> + Into<S1>> TryFrom<UriComponentTuple<S2>>
    for UriComponents<S1>
{
    type Error = ComponentError;
    #[allow(clippy::cognitive_complexity)]
    fn try_from(value: UriComponentTuple<S2>) -> Result<Self, Self::Error> {
        if let Some(uri) = value.uri {
            forbidden!(value => uri.discriminant(); rp, a, p, d, l, e, m, s);
            return Ok(Self::Full(uri));
        }
        if let Some(rp) = value.rp {
            let Some(a) = value.a else {
                missing!(Document:a);
            };
            forbidden!(value => UriKind::Document;p,d,l,e,m,s);
            return Ok(Self::RelPath { a, rp: rp.into() });
        }
        if let Some(d) = value.d {
            let Some(l) = value.l else {
                let kind = if value.e.is_some() {
                    UriKind::DocumentElement
                } else {
                    UriKind::Document
                };
                missing!(>kind; l);
            };
            let Some(a) = value.a else {
                let kind = if value.e.is_some() {
                    UriKind::DocumentElement
                } else {
                    UriKind::Document
                };
                missing!(>kind; a);
            };
            if let Some(e) = value.e {
                forbidden!(value => UriKind::DocumentElement;m,s);
                return Ok(Self::ElementComponents {
                    a,
                    p: value.p.map(Into::into),
                    l,
                    d: d.into(),
                    e: e.into(),
                });
            }
            forbidden!(value => UriKind::Document;m,s);
            return Ok(Self::DocumentComponents {
                a,
                p: value.p.map(Into::into),
                l,
                d: d.into(),
            });
        } else if let Some(m) = value.m {
            let Some(a) = value.a else {
                let kind = if value.s.is_some() {
                    UriKind::Symbol
                } else {
                    UriKind::Module
                };
                missing!(>kind; a);
            };
            if let Some(s) = value.s {
                forbidden!(value => UriKind::Symbol;d,l,e);
                return Ok(Self::SymbolComponents {
                    a,
                    p: value.p.map(Into::into),
                    m: m.into(),
                    s: s.into(),
                });
            }
            forbidden!(value => UriKind::Module;d,l,e);
            return Ok(Self::ModuleComponents {
                a,
                p: value.p.map(Into::into),
                m: m.into(),
            });
        } else if let Some(a) = value.a {
            if let Some(p) = value.p {
                forbidden!(value => UriKind::Path;e,l,s);
                return Ok(Self::PathComponents { a, p: p.into() });
            }
            forbidden!(value => UriKind::Archive;e,l,s);
            return Ok(Self::ArchiveComponents { a });
        }
        Err(ComponentError::NoValidCombination)
    }
}

impl<S: AsRef<str>> UriComponents<S> {
    /// #### Errors
    pub fn parse(
        self,
        get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
    ) -> Result<Uri, ComponentError> {
        match self {
            Self::Full(uri) => Ok(uri),
            Self::ArchiveComponents { a } => {
                get(&a).map_or(Err(ComponentError::UnknownArchive(a)), |a| Ok(Uri::from(a)))
            }
            Self::PathComponents { a, p } => Ok((get(&a)
                .ok_or(ComponentError::UnknownArchive(a))?
                / p.as_ref().parse::<UriPath>()?)
            .into()),
            Self::RelPath { a, rp } => {
                UriComponents::from_archive_relpath(a, rp.as_ref(), get).map(Uri::from)
            }
            Self::DocumentComponents { a, p, l, d } => {
                UriComponents::get_doc_uri(a, p.as_ref().map(S::as_ref), l, d.as_ref(), get)
                    .map(Uri::from)
            }
            Self::ElementComponents { a, p, l, d, e } => UriComponents::get_elem_uri(
                a,
                p.as_ref().map(S::as_ref),
                l,
                d.as_ref(),
                e.as_ref(),
                get,
            )
            .map(Uri::from),
            Self::ModuleComponents { a, p, m } => {
                UriComponents::get_mod_uri(a, p.as_ref().map(S::as_ref), m.as_ref(), get)
                    .map(Uri::from)
            }
            Self::SymbolComponents { a, p, m, s } => UriComponents::get_sym_uri(
                a,
                p.as_ref().map(S::as_ref),
                m.as_ref(),
                s.as_ref(),
                get,
            )
            .map(Uri::from),
        }
    }
}
impl UriComponents {
    #[inline]
    fn from_archive_relpath(
        a: ArchiveId,
        rp: &str,
        get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
    ) -> Result<DocumentUri, ComponentError> {
        let Some(a) = get(&a) else {
            return Err(ComponentError::UnknownArchive(a));
        };
        DocumentUri::from_archive_relpath(a, rp).map_err(Into::into)
    }

    #[allow(clippy::many_single_char_names)]
    #[inline]
    fn get_sym_uri(
        a: ArchiveId,
        p: Option<&str>,
        m: &str,
        s: &str,
        get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
    ) -> Result<SymbolUri, ComponentError> {
        Ok(Self::get_mod_uri(a, p, m, get)? | s.parse::<UriName>()?)
    }

    #[allow(clippy::many_single_char_names)]
    fn get_mod_uri(
        a: ArchiveId,
        p: Option<&str>,
        m: &str,
        get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
    ) -> Result<ModuleUri, ComponentError> {
        let Some(a) = get(&a) else {
            return Err(ComponentError::UnknownArchive(a));
        };
        let p = if let Some(p) = p {
            a / UriPath::from_str(p)?
        } else {
            a.into()
        };
        Ok(p | m.parse()?)
    }

    #[allow(clippy::many_single_char_names)]
    #[inline]
    fn get_elem_uri(
        a: ArchiveId,
        p: Option<&str>,
        l: Language,
        d: &str,
        e: &str,
        get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
    ) -> Result<DocumentElementUri, ComponentError> {
        Ok(Self::get_doc_uri(a, p, l, d, get)? & e.parse()?)
    }

    fn get_doc_uri(
        a: ArchiveId,
        p: Option<&str>,
        l: Language,
        d: &str,
        get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
    ) -> Result<DocumentUri, ComponentError> {
        let Some(a) = get(&a) else {
            return Err(ComponentError::UnknownArchive(a));
        };
        let p = if let Some(p) = p {
            a / UriPath::from_str(p)?
        } else {
            a.into()
        };
        Ok(p & (d.parse()?, l))
    }
}

pub type DocumentUriComponentFun<S, R> = fn(
    Option<DocumentUri>,
    Option<S>,
    Option<ArchiveId>,
    Option<S>,
    Option<S>,
    Option<Language>,
) -> R;

pub type DocumentUriComponentFun1<S, T, R> = fn(
    Option<DocumentUri>,
    Option<S>,
    Option<ArchiveId>,
    Option<S>,
    Option<S>,
    Option<Language>,
    T,
) -> R;

pub type DocumentUriComponentFun2<S, T1, T2, R> = fn(
    Option<DocumentUri>,
    Option<S>,
    Option<ArchiveId>,
    Option<S>,
    Option<S>,
    Option<Language>,
    T1,
    T2,
) -> R;

pub type DocumentUriComponentFun3<S, T1, T2, T3, R> = fn(
    Option<DocumentUri>,
    Option<S>,
    Option<ArchiveId>,
    Option<S>,
    Option<S>,
    Option<Language>,
    T1,
    T2,
    T3,
) -> R;

#[derive(Clone, Hash, PartialEq, Eq)]
#[impl_tools::autoimpl(Default)]
pub struct DocumentUriComponentTuple<S: AsRef<str> = String> {
    pub uri: Option<DocumentUri>,
    pub rp: Option<S>,
    pub a: Option<ArchiveId>,
    pub p: Option<S>,
    pub d: Option<S>,
    pub l: Option<Language>,
}
impl<S: AsRef<str>> DocumentUriComponentTuple<S> {
    #[inline]
    pub fn apply<R>(self, f: DocumentUriComponentFun<S, R>) -> R {
        f(self.uri, self.rp, self.a, self.p, self.d, self.l)
    }
    #[inline]
    pub fn apply1<T, R>(self, f: DocumentUriComponentFun1<S, T, R>, a: T) -> R {
        f(self.uri, self.rp, self.a, self.p, self.d, self.l, a)
    }
    #[inline]
    pub fn apply2<T1, T2, R>(self, f: DocumentUriComponentFun2<S, T1, T2, R>, a: T1, b: T2) -> R {
        f(self.uri, self.rp, self.a, self.p, self.d, self.l, a, b)
    }
    #[inline]
    pub fn apply3<T1, T2, T3, R>(
        self,
        f: DocumentUriComponentFun3<S, T1, T2, T3, R>,
        a: T1,
        b: T2,
        c: T3,
    ) -> R {
        f(self.uri, self.rp, self.a, self.p, self.d, self.l, a, b, c)
    }
}

impl<S1: AsRef<str>, S2: AsRef<str> + Into<S1>> From<DocumentUriComponentTuple<S2>>
    for UriComponentTuple<S1>
{
    fn from(
        DocumentUriComponentTuple {
            uri,
            rp,
            a,
            p,
            d,
            l,
        }: DocumentUriComponentTuple<S2>,
    ) -> Self {
        Self {
            uri: uri.map(Uri::Document),
            rp: rp.map(Into::into),
            a,
            p: p.map(Into::into),
            d: d.map(Into::into),
            l,
            ..Self::default()
        }
    }
}

#[derive(Clone)]
pub enum DocumentUriComponents<S: AsRef<str> = String> {
    Full(DocumentUri),
    RelPath {
        a: ArchiveId,
        rp: S,
    },
    Components {
        a: ArchiveId,
        p: Option<S>,
        l: Language,
        d: S,
    },
}
impl From<DocumentUriComponents<&str>> for DocumentUriComponents {
    fn from(value: DocumentUriComponents<&str>) -> Self {
        match value {
            DocumentUriComponents::Full(u) => Self::Full(u),
            DocumentUriComponents::RelPath { a, rp } => Self::RelPath {
                a,
                rp: rp.to_string(),
            },
            DocumentUriComponents::Components { a, p, l, d } => Self::Components {
                a,
                p: p.map(ToString::to_string),
                l,
                d: d.to_string(),
            },
        }
    }
}
impl<S1: AsRef<str>, S2: AsRef<str> + Into<S1>> From<DocumentUriComponents<S2>>
    for UriComponents<S1>
{
    fn from(value: DocumentUriComponents<S2>) -> Self {
        match value {
            DocumentUriComponents::Full(uri) => Self::Full(uri.into()),
            DocumentUriComponents::RelPath { a, rp } => Self::RelPath { a, rp: rp.into() },
            DocumentUriComponents::Components { a, p, l, d } => Self::DocumentComponents {
                a,
                p: p.map(Into::into),
                l,
                d: d.into(),
            },
        }
    }
}

impl<S1: AsRef<str>, S2: AsRef<str> + Into<S1>> From<DocumentUriComponents<S2>>
    for DocumentUriComponentTuple<S1>
{
    fn from(value: DocumentUriComponents<S2>) -> Self {
        match value {
            DocumentUriComponents::Full(uri) => Self {
                uri: Some(uri),
                ..Self::default()
            },
            DocumentUriComponents::RelPath { a, rp } => Self {
                a: Some(a),
                rp: Some(rp.into()),
                ..Self::default()
            },
            DocumentUriComponents::Components { a, p, l, d } => Self {
                a: Some(a),
                p: p.map(Into::into),
                l: Some(l),
                d: Some(d.into()),
                ..Self::default()
            },
        }
    }
}

impl<S1: AsRef<str>, S2: AsRef<str> + Into<S1>> TryFrom<DocumentUriComponentTuple<S2>>
    for DocumentUriComponents<S1>
{
    type Error = ComponentError;
    fn try_from(value: DocumentUriComponentTuple<S2>) -> Result<Self, Self::Error> {
        if let Some(uri) = value.uri {
            forbidden!(value => UriKind::Document; rp, a, p, d, l);
            return Ok(Self::Full(uri));
        }
        let Some(a) = value.a else {
            missing!(Document: a);
        };
        if let Some(rp) = value.rp {
            forbidden!(value => UriKind::Document;p,d,l);
            return Ok(Self::RelPath { a, rp: rp.into() });
        }
        let Some(d) = value.d else {
            missing!(Document: d);
        };
        let Some(l) = value.l else {
            missing!(Document: l);
        };
        Ok(Self::Components {
            a,
            p: value.p.map(Into::into),
            l,
            d: d.into(),
        })
    }
}
impl<S: AsRef<str>> DocumentUriComponents<S> {
    /// #### Errors
    pub fn parse(
        self,
        get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
    ) -> Result<DocumentUri, ComponentError> {
        match self {
            Self::Full(uri) => Ok(uri),
            Self::RelPath { a, rp } => UriComponents::from_archive_relpath(a, rp.as_ref(), get),
            Self::Components { a, p, l, d } => {
                UriComponents::get_doc_uri(a, p.as_ref().map(AsRef::as_ref), l, d.as_ref(), get)
            }
        }
    }
}

pub type SymbolUriComponentFun<S, R> =
    fn(Option<SymbolUri>, Option<ArchiveId>, Option<S>, Option<S>, Option<S>) -> R;

pub type SymbolUriComponentFun1<S, T, R> =
    fn(Option<SymbolUri>, Option<ArchiveId>, Option<S>, Option<S>, Option<S>, T) -> R;

pub type SymbolUriComponentFun2<S, T1, T2, R> =
    fn(Option<SymbolUri>, Option<ArchiveId>, Option<S>, Option<S>, Option<S>, T1, T2) -> R;

pub type SymbolUriComponentFun3<S, T1, T2, T3, R> =
    fn(Option<SymbolUri>, Option<ArchiveId>, Option<S>, Option<S>, Option<S>, T1, T2, T3) -> R;

#[derive(Clone, Hash, PartialEq, Eq)]
#[impl_tools::autoimpl(Default)]
pub struct SymbolUriComponentTuple<S: AsRef<str> = String> {
    pub uri: Option<SymbolUri>,
    pub a: Option<ArchiveId>,
    pub p: Option<S>,
    pub m: Option<S>,
    pub s: Option<S>,
}
impl<S: AsRef<str>> SymbolUriComponentTuple<S> {
    pub fn as_query(&self) -> impl std::fmt::Display {
        struct QueryPart<'s, S: AsRef<str>>(&'s SymbolUriComponentTuple<S>);
        impl<S: AsRef<str>> std::fmt::Display for QueryPart<'_, S> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                if let Some(uri) = &self.0.uri {
                    return write!(f, "?uri={}", uri.url_encoded());
                }
                if let Some(a) = &self.0.a {
                    write!(f, "?a={}", urlencoding::Encoded(a.as_ref()))?;
                } else {
                    return Err(std::fmt::Error);
                }

                macro_rules! fmt {
                    ($id:ident) => {
                        if let Some($id) = &self.0.$id {
                            write!(
                                f,
                                concat!("&", stringify!($id), "={}"),
                                urlencoding::Encoded($id.as_ref())
                            )?;
                        }
                    };
                }
                fmt!(p);
                fmt!(m);
                fmt!(s);
                Ok(())
            }
        }

        QueryPart(self)
    }
    #[inline]
    pub fn apply<R>(self, f: SymbolUriComponentFun<S, R>) -> R {
        f(self.uri, self.a, self.p, self.m, self.s)
    }
    #[inline]
    pub fn apply1<T, R>(self, f: SymbolUriComponentFun1<S, T, R>, a: T) -> R {
        f(self.uri, self.a, self.p, self.m, self.s, a)
    }
    #[inline]
    pub fn apply2<T1, T2, R>(self, f: SymbolUriComponentFun2<S, T1, T2, R>, a: T1, b: T2) -> R {
        f(self.uri, self.a, self.p, self.m, self.s, a, b)
    }
    #[inline]
    pub fn apply3<T1, T2, T3, R>(
        self,
        f: SymbolUriComponentFun3<S, T1, T2, T3, R>,
        a: T1,
        b: T2,
        c: T3,
    ) -> R {
        f(self.uri, self.a, self.p, self.m, self.s, a, b, c)
    }
}

impl<S1: AsRef<str>, S2: AsRef<str> + Into<S1>> From<SymbolUriComponentTuple<S2>>
    for UriComponentTuple<S1>
{
    fn from(SymbolUriComponentTuple { uri, a, p, m, s }: SymbolUriComponentTuple<S2>) -> Self {
        Self {
            uri: uri.map(Uri::Symbol),
            a,
            p: p.map(Into::into),
            m: m.map(Into::into),
            s: s.map(Into::into),
            ..Self::default()
        }
    }
}

#[derive(Clone)]
pub enum SymbolUriComponents<S: AsRef<str> = String> {
    Full(SymbolUri),
    Components {
        a: ArchiveId,
        p: Option<S>,
        m: S,
        s: S,
    },
}
impl<S1: AsRef<str>, S2: AsRef<str> + Into<S1>> From<SymbolUriComponents<S2>>
    for UriComponents<S1>
{
    fn from(value: SymbolUriComponents<S2>) -> Self {
        match value {
            SymbolUriComponents::Full(uri) => Self::Full(uri.into()),
            SymbolUriComponents::Components { a, p, m, s } => Self::SymbolComponents {
                a,
                p: p.map(Into::into),
                m: m.into(),
                s: s.into(),
            },
        }
    }
}

impl<S1: AsRef<str>, S2: AsRef<str> + Into<S1>> From<SymbolUriComponents<S2>>
    for SymbolUriComponentTuple<S1>
{
    fn from(value: SymbolUriComponents<S2>) -> Self {
        match value {
            SymbolUriComponents::Full(uri) => Self {
                uri: Some(uri),
                ..Self::default()
            },
            SymbolUriComponents::Components { a, p, m, s } => Self {
                a: Some(a),
                p: p.map(Into::into),
                m: Some(m.into()),
                s: Some(s.into()),
                ..Self::default()
            },
        }
    }
}

impl<S1: AsRef<str>, S2: AsRef<str> + Into<S1>> TryFrom<SymbolUriComponentTuple<S2>>
    for SymbolUriComponents<S1>
{
    type Error = ComponentError;
    fn try_from(value: SymbolUriComponentTuple<S2>) -> Result<Self, Self::Error> {
        if let Some(uri) = value.uri {
            forbidden!(value => UriKind::Symbol; a,m,s);
            return Ok(Self::Full(uri));
        }
        let Some(a) = value.a else {
            missing!(Symbol: a);
        };
        let Some(m) = value.m else {
            missing!(Symbol: m);
        };
        let Some(s) = value.s else {
            missing!(Symbol: s);
        };
        Ok(Self::Components {
            a,
            p: value.p.map(Into::into),
            m: m.into(),
            s: s.into(),
        })
    }
}
impl<S: AsRef<str>> SymbolUriComponents<S> {
    /// #### Errors
    pub fn parse(
        self,
        get: impl FnOnce(&ArchiveId) -> Option<ArchiveUri>,
    ) -> Result<SymbolUri, ComponentError> {
        match self {
            Self::Full(uri) => Ok(uri),
            Self::Components { a, p, m, s } => UriComponents::get_sym_uri(
                a,
                p.as_ref().map(AsRef::as_ref),
                m.as_ref(),
                s.as_ref(),
                get,
            ),
        }
    }
}

// --------------------------------------------------------------------------------------------------------------
macro_rules! forbidden {
    ($value:ident => $kind:expr;$($f:ident),*) => {{
        let mut ret = ArrayVec::<UriComponentKind, 8>::new();
        $(
            if $value.get(stringify!($f)).is_some() { ret.push(UriComponentKind::$f); }
        )?
    if !ret.is_empty() { return Err(ComponentError::InvalidComponents($kind,InvalidComponents(ret)).into()) }
    }}
}
macro_rules! need {
    ($value:ident[$t:ident] => $kind:ident;$f:ident) => {
        $value
            .get(stringify!($f))
            .map(|s| $t::from_str(s.as_ref()))
            .ok_or(ComponentError::MissingComponents(
                UriKind::$kind,
                UriComponentKind::$f,
            ))??
    };
    ($value:ident => $kind:ident;$f:ident) => {
        $value
            .get(stringify!($f))
            .ok_or(ComponentError::MissingComponents(
                UriKind::$kind,
                UriComponentKind::$f,
            ))?
    };
}

pub trait UriComponentsTrait {
    type S<'s>: AsRef<str> + 's
    where
        Self: 's;
    fn get<'slf>(&'slf self, key: &str) -> Option<Self::S<'slf>>;
    /// ### Errors
    fn kind(&self) -> Result<UriKind, ComponentError> {
        if let Some(uri) = self.get("uri") {
            return uri
                .as_ref()
                .parse()
                .map_err(ComponentError::Parse)
                .map(|uri: Uri| uri.kind());
        }
        if self.get("a").is_none() {
            forbidden!(self => UriKind::Base;p,d,l,e,m,s,rp);
            return Ok(UriKind::Base);
        }
        if self.get("rp").is_some() {
            forbidden!(self => UriKind::Document;p,d,l,e,m,s);
            return Ok(UriKind::Document);
        }
        if self.get("m").is_some() {
            forbidden!(self => UriKind::Module; d,e,l);
            if self.get("s").is_some() {
                Ok(UriKind::Symbol)
            } else {
                Ok(UriKind::Module)
            }
        } else if self.get("d").is_some() {
            forbidden!(self => UriKind::Module; s);
            if self.get("l").is_none() {
                return Err(ComponentError::MissingComponents(
                    UriKind::Document,
                    UriComponentKind::l,
                ));
            }
            if self.get("e").is_some() {
                Ok(UriKind::DocumentElement)
            } else {
                Ok(UriKind::Document)
            }
        } else if self.get("p").is_some() {
            Ok(UriKind::Path)
        } else {
            Ok(UriKind::Archive)
        }
    }

    /// #### Errors
    fn as_document(&self) -> Result<DocumentUriComponents<Self::S<'_>>, ComponentError> {
        if let Some(uri) = self.get("uri") {
            return Ok(DocumentUriComponents::Full(DocumentUri::from_str(
                uri.as_ref(),
            )?));
        }
        let a = need!(self[ArchiveId] => Document;a);
        if let Some(rp) = self.get("rp") {
            forbidden!(self => UriKind::Document;p,d,l,e,m,s);
            Ok(DocumentUriComponents::RelPath { a, rp })
        } else {
            forbidden!(self => UriKind::Document;e,m,s);
            let p = self.get("p");
            let l = need!(self[Language] => Document;l);
            let d = need!(self => Document;d);
            Ok(DocumentUriComponents::Components { a, p, l, d })
        }
    }

    /// #### Errors
    fn as_comps(&self) -> Result<UriComponents<Self::S<'_>>, ComponentError> {
        if let Some(uri) = self.get("uri") {
            return Ok(UriComponents::Full(Uri::from_str(uri.as_ref())?));
        }
        if let Some(rp) = self.get("rp") {
            let a = need!(self[ArchiveId] => Document;a);
            forbidden!(self => UriKind::Document;p,d,l,e,m,s);
            return Ok(UriComponents::RelPath { a, rp });
        }
        let p = self.get("p");
        let a = need!(self[ArchiveId] => DocumentElement;a);
        if let Some(e) = self.get("e") {
            let l = need!(self[Language] => DocumentElement;l);
            let d = need!(self => DocumentElement;d);
            forbidden!(self => UriKind::DocumentElement;m,s);
            return Ok(UriComponents::ElementComponents { a, p, l, d, e });
        }
        if let Some(d) = self.get("d") {
            forbidden!(self => UriKind::Document;m,s);
            let l = need!(self[Language] => DocumentElement;l);
            return Ok(UriComponents::DocumentComponents { a, p, l, d });
        }
        if let Some(s) = self.get("s") {
            forbidden!(self => UriKind::Symbol;d,l,e);
            let m = need!(self => Symbol;m);
            return Ok(UriComponents::SymbolComponents { a, p, m, s });
        }
        if let Some(m) = self.get("m") {
            forbidden!(self => UriKind::Symbol;d,l,e);
            return Ok(UriComponents::ModuleComponents { a, p, m });
        }
        if let Some(p) = p {
            Ok(UriComponents::PathComponents { a, p })
        } else {
            Ok(UriComponents::ArchiveComponents { a })
        }
    }
}

impl<H: std::hash::BuildHasher, K: std::borrow::Borrow<str> + Eq + std::hash::Hash, V: AsRef<str>>
    UriComponentsTrait for std::collections::HashMap<K, V, H>
{
    type S<'s>
        = &'s V
    where
        Self: 's;
    #[inline]
    fn get<'slf>(&'slf self, key: &str) -> Option<Self::S<'slf>> {
        Self::get(self, key)
    }
}

#[cfg(feature = "leptos")]
impl UriComponentsTrait for leptos_router::params::ParamsMap {
    type S<'s> = &'s str;
    #[inline]
    fn get(&self, key: &str) -> Option<&str> {
        self.get_str(key)
    }
}

crate::tests! {
    uri_components {
        use crate::BaseUri;
        crate::compfun!(
            fn foo(comps:Uri,get:impl FnOnce(&ArchiveId) -> Option<ArchiveUri>) -> Result<Uri,ComponentError> {
                let uri = comps?.parse(get)?;
                Ok(uri)
            }
        );
        let uricomps : UriComponentTuple<String> =
            UriComponents::<String>::Full(
                Uri::from_str("http://example.org?a=foo/bar&p=baz&d=doc&l=en").expect("works")
            ).into();
        uricomps.apply1(foo,|_:&ArchiveId| None).expect("works");

        let uricomps : UriComponentTuple<&str> = UriComponents::<&str>::RelPath {
            a:"foo/bar".parse().expect("works"),
            rp:"foo/bar/baz/doc.en.html"
        }.into();
        let uricomps : UriComponentTuple<String> = UriComponents::<String>::RelPath {
            a:"foo/bar".parse().expect("works"),
            rp:"foo/bar/baz/doc.en.html".to_string()
        }.into();
        uricomps.apply1(foo,|i:&ArchiveId| Some(BaseUri::from_str("http://example.org").expect("works") & i.clone())).expect("works");
    };
    doc_components {
        use crate::BaseUri;
        crate::compfun!(
            fn foo(comps:DocumentUri,get:impl FnOnce(&ArchiveId) -> Option<ArchiveUri>) -> Result<DocumentUri,ComponentError> {
                let uri = comps?.parse(get)?;
                Ok(uri)
            }
        );
        let uricomps : DocumentUriComponentTuple<String> =
            DocumentUriComponents::<String>::Full(
                DocumentUri::from_str("http://example.org?a=foo/bar&p=baz&d=doc&l=en").expect("works")
            ).into();
        uricomps.apply1(foo,|_:&ArchiveId| None).expect("works");

        let uricomps : DocumentUriComponentTuple<&str> = DocumentUriComponents::<&str>::RelPath {
            a:"foo/bar".parse().expect("works"),
            rp:"foo/bar/baz/doc.en.html"
        }.into();
        let uricomps : DocumentUriComponentTuple<String> = DocumentUriComponents::<String>::RelPath {
            a:"foo/bar".parse().expect("works"),
            rp:"foo/bar/baz/doc.en.html".to_string()
        }.into();
        uricomps.apply1(foo,|i:&ArchiveId| Some(BaseUri::from_str("http://example.org").expect("works") & i.clone())).expect("works");
    };
    sym_components {
        use crate::BaseUri;
        crate::compfun!(
            fn foo(comps:SymbolUri,get:impl FnOnce(&ArchiveId) -> Option<ArchiveUri>) -> Result<SymbolUri,ComponentError> {
                let uri = comps?.parse(get)?;
                Ok(uri)
            }
        );
        let uricomps : SymbolUriComponentTuple<String> =
            SymbolUriComponents::<String>::Full(
                SymbolUri::from_str("http://example.org?a=foo/bar&p=baz&m=mod&s=symbol").expect("works")
            ).into();
        uricomps.apply1(foo,|_:&ArchiveId| None).expect("works");

        let uricomps : SymbolUriComponentTuple<&str> = SymbolUriComponents::<&str>::Components {
            a:"foo/bar".parse().expect("works"),
            p:Some("baz"),m:"mod",s:"symbol"
        }.into();
        let uricomps : SymbolUriComponentTuple<String> = SymbolUriComponents::<String>::Components {
            a:"foo/bar".parse().expect("works"),
            p:Some("baz".to_string()),m:"mod".to_string(),s:"symbol".to_string()
        }.into();
        uricomps.apply1(foo,|i:&ArchiveId| Some(BaseUri::from_str("http://example.org").expect("works") & i.clone())).expect("works");
    }
}
