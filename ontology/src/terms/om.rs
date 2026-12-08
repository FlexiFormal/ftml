use crate::terms::arguments::MaybeSequence;
use crate::terms::helpers::IntoTerm;
use crate::terms::{ApplicationTerm, BindingTerm, VarOrSym};

use super::Variable;
use super::{Argument, BoundArgument, Term};
use ftml_uris::{
    DocumentElementUri, Id, IsDomainUri, Language, ModuleUri, PathUri, SimpleUriName, SymbolUri,
    UriName, UriWithPath,
};
use openmath::ser::{AsOMS, Omv};
use openmath::{OM, OMMaybeForeign, OMSerializable};
use std::hint::unreachable_unchecked;
use std::str::FromStr;

macro_rules! TODO {
    () => {
        todo!()
    }; //() => { TODO };
}

macro_rules! uri {
    ($(  $name:ident  $(  : $t:ty := $l:literal)?   $( = $lb:literal )?  ),* $(,)?) => {
        $(
            uri!{@go
                $name $( : $t := $l )? $( = $lb )?
            }
        )*
    };
    (@go $name:ident = $l:literal) => {
            pub static $name: std::sync::LazyLock<SymbolUri> = std::sync::LazyLock::new(||
                MOD.clone() | $l.parse::<ftml_uris::UriName>().expect("Is a valid URI")
            );
    };
    (@go $name:ident : $t:ty := $l:literal) => {
            pub static $name: std::sync::LazyLock<$t> = std::sync::LazyLock::new(||
                $l.parse().expect("Is a valid URI")
            );
    }
}

uri! {
    MOD:ModuleUri := "http://mathhub.info?a=FTML/meta&m=OpenMath",
    RESOLVED_VARIABLE_URI = "variable uri",
    SEQUENCE_ARGUMENT = "sequence argument",
    SEQUENCE_ARGUMENT_ONE = "sequence argument one",
    NOTATED = "variable notation",
    PRESENTATION = "presentation",
    IS_BOUND_APP = "binding application",
    NONE = "none"
}

impl openmath::ser::OMSerializable for Term {
    fn as_openmath<'s, S: openmath::ser::OMSerializer<'s>>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Err> {
        let presentation = match self {
            Self::Symbol { presentation, .. } | Self::Var { presentation, .. } => {
                presentation.as_ref()
                //do_presentation(serializer, presentation.as_ref(), self)
            }
            Self::Application(a) => a.presentation.as_ref(), //do_presentation(serializer, a.presentation.as_ref(), self),
            Self::Bound(a) => a.presentation.as_ref(), //do_presentation(serializer, a.presentation.as_ref(), self),
            _ => TODO!(),
        };
        if let Some(VarOrSym::Sym(uri)) = presentation {
            serializer.omattr(
                std::iter::once((&*PRESENTATION, &uri.as_oms())),
                NoPres(self),
            )
        } else if let Some(VarOrSym::Var(v)) = presentation {
            serializer.omattr(std::iter::once((&*PRESENTATION, v)), NoPres(self))
        } else {
            NoPres(self).as_openmath(serializer)
        }
    }
}

struct NoPres<'t>(&'t Term);
impl openmath::ser::OMSerializable for NoPres<'_> {
    // TODO: is_sequence
    fn as_openmath<'s, S: openmath::ser::OMSerializer<'s>>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Err> {
        match self.0 {
            Term::Symbol { uri, .. } => uri.as_oms().as_openmath(serializer),
            Term::Var { variable, .. } => variable.as_openmath(serializer),
            Term::Application(app) => serializer.oma(
                &app.head,
                app.arguments.iter().map(|a| match a {
                    Argument::Simple(a) => either_of::EitherOf3::A(a),
                    Argument::Sequence(MaybeSequence::One(e)) => {
                        either_of::EitherOf3::B(OneAsSequence(e))
                    }
                    Argument::Sequence(MaybeSequence::Seq(e)) => {
                        either_of::EitherOf3::C(SequenceArgument(e))
                    }
                }),
            ),
            Term::Bound(b) => binding_term(b, serializer),
            _ => TODO!(),
        }
    }
}

impl openmath::ser::OMSerializable for Variable {
    fn as_openmath<'s, S: openmath::ser::OMSerializer<'s>>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Err> {
        match self {
            Self::Name {
                name,
                notated: Some(notated),
            } => serializer.omattr(std::iter::once((&*NOTATED, &Omv(notated))), &Omv(name)),
            Self::Name { name, .. } => serializer.omv(name),
            Self::Ref {
                declaration,
                is_sequence: Some(true),
            } => serializer.omattr(
                [
                    (&*RESOLVED_VARIABLE_URI, &either::Left(declaration.as_oms())),
                    (
                        &*ftml_uris::metatheory::SEQUENCE_TYPE,
                        &either::Right(ftml_uris::metatheory::SEQUENCE_TYPE.as_oms()),
                    ),
                ]
                .into_iter(),
                &Omv(declaration.name()),
            ),
            Self::Ref { declaration, .. } => serializer.omattr(
                std::iter::once((&*RESOLVED_VARIABLE_URI, &declaration.as_oms())),
                &Omv(declaration.name()),
            ),
        }
    }
}

struct OneAsSequence<'t>(&'t Term);
impl openmath::ser::OMSerializable for OneAsSequence<'_> {
    fn as_openmath<'s, S: openmath::ser::OMSerializer<'s>>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Err> {
        serializer.omattr(
            std::iter::once((&*SEQUENCE_ARGUMENT_ONE, &SEQUENCE_ARGUMENT_ONE.as_oms())),
            self.0,
        )
    }
}

struct SequenceArgument<'t>(&'t [Term]);
impl openmath::ser::OMSerializable for SequenceArgument<'_> {
    fn as_openmath<'s, S: openmath::ser::OMSerializer<'s>>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Err> {
        struct SeqExpr<'t>(&'t [Term]);
        impl openmath::ser::OMSerializable for SeqExpr<'_> {
            fn as_openmath<'s, S: openmath::ser::OMSerializer<'s>>(
                &self,
                serializer: S,
            ) -> Result<S::Ok, S::Err> {
                serializer.oma(
                    ftml_uris::metatheory::SEQUENCE_EXPRESSION.as_oms(),
                    self.0.iter(),
                )
            }
        }
        serializer.omattr(
            std::iter::once((&*SEQUENCE_ARGUMENT, &SEQUENCE_ARGUMENT.as_oms())),
            SeqExpr(self.0),
        )
    }
}

struct OmaInBind<'a, H: OMSerializable, A: OMSerializable> {
    head: H,
    args: &'a [A],
}
impl<H: OMSerializable, A: OMSerializable> openmath::ser::OMSerializable for OmaInBind<'_, H, A> {
    fn as_openmath<'s, S: openmath::ser::OMSerializer<'s>>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Err> {
        serializer.oma(&self.head, self.args.iter())
    }
}

fn binding_term<'s, S: openmath::ser::OMSerializer<'s>>(
    b: &BindingTerm,
    serializer: S,
) -> Result<S::Ok, S::Err> {
    let len = match &*b.arguments {
        [BoundArgument::Bound(a), BoundArgument::Simple(bd)] => {
            return serializer.ombind(&b.head, std::iter::once(Var(&a.var, false)), bd);
        }
        [
            BoundArgument::BoundSeq(MaybeSequence::One(v)),
            BoundArgument::Simple(bd),
        ] => {
            return serializer.ombind(&b.head, std::iter::once(Var(&v.var, true)), bd);
        }
        [
            BoundArgument::BoundSeq(MaybeSequence::Seq(v)),
            BoundArgument::Simple(bd),
        ] => {
            return serializer.ombind(&b.head, v.iter().map(|v| Var(&v.var, false)), bd);
        }
        ls => ls.len(),
    };

    let Some(BoundArgument::Simple(bd)) = b.arguments.last() else {
        return Err(openmath::ser::Error::custom("Malformed binding term"));
    };
    TODO!()
    /*
    serializer.omattr(
        std::iter::once((&*IS_BOUND_APP, len)),
        Binder {
            args: &b.arguments[..b.arguments.len() - 1],
            hob:HeadOrBd::Both(&b.head, bd)
        },
    )
     */
}

/*
struct Binder<'s, H: OMSerializable> {
    args: &'s [BoundArgument],
    hob: HeadOrBd<'s,H>
}
enum HeadOrBd<'s, H: OMSerializable> {
    Head(&'s H),
    Body(&'s H),
    Both(&'s H,&'s H)
}

impl<H: OMSerializable> openmath::ser::OMSerializable for Binder<'_, H> {
    fn as_openmath<'s, S: openmath::ser::OMSerializer<'s>>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Err> {
        let Some(next) = self.args.first() else {
            return match self.hob {
                HeadOrBd::Head(t) | HeadOrBd::Body(t) => self.bd.as_openmath(serializer),
                HeadOrBd::Both(h, b) => serializer.oma(h, std::iter::once(b))
            }
        };
        match next {
            BoundArgument::Bound(a) => {
                let (h,b) = match self.hob {
                    HeadOrBd::Both(h, b) => (either::Left(h),either::Left(Self {
                        args:&self.args[1..],
                        hob:HeadOrBd::Body(b)
                    })),
                    HeadOrBd::Body(b) => (either::Right(IS_BOUND_APP.clone()),either::Left(b)),
                    HeadOrBd::Head(h) => (either::Left(h),either::Right(NONE.clone()))
                };
                serializer.ombind(h, std::iter::once(Var(&a.var, false)),b);
            }
            BoundArgument::BoundSeq(MaybeSequence::One(v)) => {
                let next = Self {
                    head:self.head,
                    args:&self.args[1..],
                    bd:self.bd
                };
                serializer.ombind(&b.head, std::iter::once(Var(&v.var, true)), bd);
            }
            BoundArgument::BoundSeq(MaybeSequence::Seq(v)) => {
                serializer.ombind(&b.head, v.iter().map(|v| Var(&v.var, false)), bd);
            }
    }
}
 */

// -----------------------------------------------------------------------------------------

#[derive(Debug)]
pub enum IntermediateTerm {
    Term(Term),
    Element(DocumentElementUri),
    ArgumentSequenceOne(Term),
    ArgumentSequence(Box<[Term]>),
}
impl TryInto<Term> for IntermediateTerm {
    type Error = Error;
    fn try_into(self) -> Result<Term, Self::Error> {
        match self {
            Self::Term(t) => Ok(t),
            Self::Element(_) => Err(Error::UriParser(
                ftml_uris::errors::UriParseError::TooManyPartsFor {
                    uri_kind: ftml_uris::UriKind::Symbol,
                },
            )),
            Self::ArgumentSequenceOne(_) | Self::ArgumentSequence(_) => Err(Error::Misplaced),
        }
    }
}

impl IntermediateTerm {
    fn from_om(om: openmath::OM<'_, Self>, cd_base: &str, attrs: Attrs) -> Result<Self, Error> {
        match om {
            OM::OMS { cd, name, .. } => {
                let path: PathUri = cd_base.parse()?;
                if let Some((d, l)) = cd.split_once("&l=").or_else(|| cd.split_once("&amp;l=")) {
                    let elem =
                        path & (
                            SimpleUriName::from_str(d)?,
                            Language::from_str(l)
                                .map_err(|_| ftml_uris::errors::UriParseError::InvalidLanguage)?,
                        ) & UriName::from_str(&name)?;
                    Ok(Self::Element(elem))
                } else {
                    let sym = path | UriName::from_str(&cd)? | UriName::from_str(&name)?;
                    Ok(Self::Term(Term::Symbol {
                        uri: sym,
                        presentation: attrs.presentation,
                    }))
                }
            }
            OM::OMV { .. } if let Some(uri) = attrs.resolved_variable_uri => {
                Ok(Self::Term(Term::Var {
                    variable: Variable::Ref {
                        declaration: uri,
                        is_sequence: Some(attrs.seq_var),
                    },
                    presentation: attrs.presentation,
                }))
            }
            OM::OMV { name, .. } => Ok(Self::Term(Term::Var {
                variable: Variable::Name {
                    name: Id::from_str(&name)?,
                    notated: attrs.notated,
                },
                presentation: attrs.presentation,
            })),
            OM::OMA {
                applicant: Self::Term(head),
                arguments,
                ..
            } => Ok(Self::Term(Term::Application(ApplicationTerm::new(
                head,
                arguments
                    .into_iter()
                    .map(|t| match t {
                        Self::Element(_) => Err(Error::UriParser(
                            ftml_uris::errors::UriParseError::TooManyPartsFor {
                                uri_kind: ftml_uris::UriKind::Symbol,
                            },
                        )),
                        Self::Term(t) => Ok(Argument::Simple(t)),
                        Self::ArgumentSequence(s) => Ok(Argument::Sequence(MaybeSequence::Seq(s))),
                        Self::ArgumentSequenceOne(t) => {
                            Ok(Argument::Sequence(MaybeSequence::One(t)))
                        }
                    })
                    .collect::<Result<Box<[Argument]>, _>>()?,
                attrs.presentation,
            )))),
            o => Err(Error::Unsupported(o.kind())),
        }
    }
}

#[derive(Default)]
struct Attrs {
    seq_arg: bool,
    single_seq: bool,
    seq_var: bool,
    presentation: Option<VarOrSym>,
    resolved_variable_uri: Option<DocumentElementUri>,
    notated: Option<Id>,
}
impl Attrs {
    fn parse(om: &mut openmath::OM<'_, IntermediateTerm>, cd_base: &str) -> Self {
        let mut ret = Self::default();

        for a in std::mem::take(om.attrs_mut()) {
            //println!("attribute {a:?}\nin cd_base: {cd_base}");

            if PRESENTATION.is_om_attr(&a, cd_base).is_some() {
                match a.value {
                    OMMaybeForeign::OM(IntermediateTerm::Term(Term::Var { variable, .. })) => {
                        ret.presentation = Some(VarOrSym::Var(variable));
                    }
                    OMMaybeForeign::OM(IntermediateTerm::Term(Term::Symbol { uri, .. })) => {
                        ret.presentation = Some(VarOrSym::Sym(uri));
                    }
                    _ => (),
                }
                continue;
            }
            if ftml_uris::metatheory::SEQUENCE_TYPE
                .is_om_attr(&a, cd_base)
                .is_some()
            {
                if let OMMaybeForeign::OM(IntermediateTerm::Term(Term::Symbol { uri, .. })) =
                    a.value
                    && uri == *ftml_uris::metatheory::SEQUENCE_TYPE
                {
                    ret.seq_var = true;
                }
                continue;
            }
            if RESOLVED_VARIABLE_URI.is_om_attr(&a, cd_base).is_some() {
                if let OMMaybeForeign::OM(IntermediateTerm::Element(uri)) = a.value {
                    ret.resolved_variable_uri = Some(uri);
                }
                continue;
            }
            if NOTATED.is_om_attr(&a, cd_base).is_some() {
                if let OMMaybeForeign::OM(IntermediateTerm::Term(Term::Var {
                    variable: Variable::Name { name, .. },
                    ..
                })) = a.value
                {
                    ret.notated = Some(name);
                }
                continue;
            }
            if SEQUENCE_ARGUMENT_ONE.is_om_attr(&a, cd_base).is_some() {
                ret.single_seq = true;
                continue;
            }
            if SEQUENCE_ARGUMENT.is_om_attr(&a, cd_base).is_some() {
                ret.seq_arg = true;
            }
        }
        ret
    }
}

impl openmath::de::OMDeserializable<'_> for Term {
    type Ret = IntermediateTerm;
    type Err = Error;
    #[allow(clippy::too_many_lines)]
    fn from_openmath(
        mut om: openmath::OM<'_, IntermediateTerm>,
        cd_base: &str,
    ) -> Result<IntermediateTerm, Self::Err>
    where
        Self: Sized,
    {
        let attrs = Attrs::parse(&mut om, cd_base);
        let is_arg_seq = attrs.seq_arg;
        let is_arg_seq_one = attrs.single_seq;
        let tm = IntermediateTerm::from_om(om, cd_base, attrs)?;
        if is_arg_seq {
            let IntermediateTerm::Term(Self::Application(app)) = tm else {
                return Ok(tm);
            };
            if !ftml_uris::metatheory::SEQUENCE_EXPRESSION.term_is(&app.head)
                || app
                    .arguments
                    .iter()
                    .any(|a| !matches!(a, Argument::Simple(_)))
            {
                return Ok(IntermediateTerm::Term(Self::Application(app)));
            }
            Ok(IntermediateTerm::ArgumentSequence(
                app.arguments
                    .iter()
                    .map(|a| {
                        let Argument::Simple(t) = a else {
                            // SAFETY: app.arguments.iter().any() check above
                            unsafe { unreachable_unchecked() }
                        };
                        t.clone()
                    })
                    .collect(),
            ))
        } else if is_arg_seq_one {
            let IntermediateTerm::Term(tm) = tm else {
                return Ok(tm);
            };
            Ok(IntermediateTerm::ArgumentSequenceOne(tm))
        } else {
            Ok(tm)
        }
    }
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum Error {
    #[error("uri parse error: {0}")]
    UriParser(#[from] ftml_uris::errors::UriParseError),
    #[error("uri segment parse error: {0}")]
    SegmentParser(#[from] ftml_uris::errors::SegmentParseError),
    #[error("unsupported OpenMath kind: {0}")]
    Unsupported(openmath::OMKind),
    #[error("misplaced application argument")]
    Misplaced,
}

struct Var<'a>(&'a Variable, bool);
impl openmath::ser::BindVar for Var<'_> {
    fn name(&self) -> impl std::fmt::Display {
        match self.0 {
            Variable::Name { name, .. } => name.as_ref(),
            Variable::Ref { declaration, .. } => declaration.name().last(),
        }
    }
    fn attrs(&self) -> impl ExactSizeIterator<Item: openmath::ser::OMAttr> {
        match (self.0, self.1) {
            (Variable::Name { .. }, false) => either_of::EitherOf3::A(std::iter::empty()),
            (Variable::Name { .. }, true) => either_of::EitherOf3::B(std::iter::once((
                &*SEQUENCE_ARGUMENT_ONE,
                either::Left(&*SEQUENCE_ARGUMENT_ONE),
            ))),
            (Variable::Ref { declaration, .. }, false) => either_of::EitherOf3::B(std::iter::once(
                (&*RESOLVED_VARIABLE_URI, either::Right(declaration)),
            )),
            (Variable::Ref { declaration, .. }, true) => either_of::EitherOf3::C(
                [
                    (&*RESOLVED_VARIABLE_URI, either::Right(declaration)),
                    (
                        &*SEQUENCE_ARGUMENT_ONE,
                        either::Left(&*SEQUENCE_ARGUMENT_ONE),
                    ),
                ]
                .into_iter(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use ftml_uris::{DocumentElementUri, Id, ModuleUri, SymbolUri};
    use openmath::{OMDeserializable, OMSerializable};

    use crate::terms::{ApplicationTerm, Argument, MaybeSequence, Term, Variable};

    macro_rules! lz {
        ($name:ident : $t:ty = $e:expr) => {
            static $name: std::sync::LazyLock<$t> = std::sync::LazyLock::new(|| $e);
        };
        (! $name:ident : $t:ty = $e:expr ) => {
            static $name: std::sync::LazyLock<$t> = std::sync::LazyLock::new(|| $e.expect("valid"));
        };
    }

    lz!(! VAR_REF_X : DocumentElementUri = "https://test.org?a=narf/zort&d=module&l=en&e=x".parse());
    lz!(! VAR_X : Id = "x".parse());
    lz!(! VAR_Y : Id = "y".parse());
    lz!(! ID : Id = "id".parse());

    lz!(! SYM_A : SymbolUri = "https://test.org?a=narf/zort&m=module&s=symbol".parse());
    lz!(! PRES : SymbolUri = "https://test.org?a=narf/zort&m=module&s=presentation".parse());

    lz!(OMS_A:Term = Term::Symbol { uri: SYM_A.clone(), presentation: None });
    lz!(OMS_B:Term = Term::Symbol {uri:SYM_A.clone(), presentation: Some(PRES.clone().into())});
    lz!(OMV_REF_A:Term = Term::Var { variable: Variable::Ref { declaration: VAR_REF_X.clone(), is_sequence: Some(true) }, presentation: None });
    lz!(OMV_NOT_B:Term = Term::Var { variable: Variable::Name { name: VAR_Y.clone(), notated: Some(ID.clone()) }, presentation: Some(PRES.clone().into())});

    lz!(OMV_X:Term = Term::Var { variable: Variable::Name { name: VAR_X.clone(), notated: None }, presentation: None});
    lz!(OMV_Y:Term = Term::Var { variable: Variable::Name { name: VAR_Y.clone(), notated: None }, presentation: None});

    lz!(OMA_A: Term = Term::Application(ApplicationTerm::new(OMS_A.clone(), Box::new([
        Argument::Simple(OMS_B.clone()),
        Argument::Sequence(MaybeSequence::One(OMV_REF_A.clone())),
        Argument::Sequence(MaybeSequence::Seq(Box::new([OMV_X.clone(),OMV_Y.clone()])))
    ]), None)));

    macro_rules! check {
        ($e:expr) => {
            println!("{}", $e.xml(true));
            assert_eq!(
                Term::from_openmath_xml(&$e.xml(true).to_string()).expect("parses"),
                *$e
            )
        };
    }

    #[test]
    fn oms() {
        check!(OMS_A);
        check!(OMS_B);
    }

    #[test]
    fn omv() {
        check!(OMV_REF_A);
        check!(OMV_NOT_B);
    }

    #[test]
    fn oma() {
        check!(OMA_A);
    }
}
