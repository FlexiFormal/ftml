use ftml_uris::Id;
use smallvec::SmallVec;

use crate::{
    narrative::{
        DocumentRange,
        elements::problems::{
            BlockFeedback, CheckedResult, FillinFeedback, FillinFeedbackKind, ProblemFeedback,
            ProblemResponse, ProblemResponseType,
        },
    },
    utils::{Float, SVec},
};

#[allow(clippy::unsafe_derive_deserialize)]
#[derive(Clone, Debug, Default)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize, bincode::Decode, bincode::Encode)
)]
#[cfg_attr(
    feature = "serde-lite",
    derive(serde_lite::Serialize, serde_lite::Deserialize)
)]
#[cfg_attr(feature = "typescript", wasm_bindgen::prelude::wasm_bindgen)]
#[cfg_attr(feature = "utoipa", derive(utoipa::ToSchema))]
pub struct Solutions(Box<[SolutionData]>);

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
pub enum SolutionData {
    Solution {
        html: Box<str>,
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        answer_class: Option<Id>,
    },
    ChoiceBlock(ChoiceBlock),
    FillInSol(FillInSol),
}

#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq, Default)]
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
pub enum ChoiceBlockStyle {
    #[default]
    Block,
    Inline,
    Dropdown,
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
pub struct ChoiceBlock {
    pub multiple: bool,
    pub block_style: ChoiceBlockStyle,
    pub range: DocumentRange,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub styles: Box<[Id]>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub choices: Box<[Choice]>,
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
pub struct Choice {
    pub correct: bool,
    pub verdict: Box<str>,
    pub feedback: Box<str>,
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
pub struct FillInSol {
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub width: Option<f32>,
    #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
    pub opts: Vec<FillInSolOption>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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
pub enum FillInSolOption {
    Exact {
        value: Box<str>,
        verdict: bool,
        feedback: Box<str>,
    },
    NumericalRange {
        #[cfg_attr(feature = "serde", bincode(with_serde))]
        #[cfg_attr(feature = "typescript", tsify(type = "number | undefined"))]
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        from: Option<Float>,
        #[cfg_attr(feature = "serde", bincode(with_serde))]
        #[cfg_attr(feature = "typescript", tsify(type = "number | undefined"))]
        #[cfg_attr(any(feature = "serde", feature = "serde-lite"), serde(default))]
        to: Option<Float>,
        verdict: bool,
        feedback: Box<str>,
    },
    Regex {
        regex: crate::utils::regex::Regex,
        verdict: bool,
        feedback: Box<str>,
    },
}

impl FillInSolOption {
    pub fn add_feedback(&mut self, fb: Box<str>) {
        match self {
            Self::Exact { feedback, .. }
            | Self::NumericalRange { feedback, .. }
            | Self::Regex { feedback, .. } => *feedback = fb,
        }
    }
    #[allow(clippy::cast_precision_loss)]
    #[must_use]
    pub fn from_values(kind: &str, value: &str, verdict: bool) -> Option<Self> {
        use std::str::FromStr;
        match kind {
            "exact" => Some(Self::Exact {
                value: value.to_string().into(),
                verdict,
                feedback: String::new().into(),
            }),
            "numrange" => {
                let (s, neg) = value
                    .strip_prefix('-')
                    .map_or((value, false), |s| (s, true));
                let (from, to) = if let Some((from, to)) = s.split_once('-') {
                    (from, to)
                } else {
                    ("", s)
                };
                let from = if from.contains('.') {
                    Some(f32::from_str(from).ok()?)
                } else if from.is_empty() {
                    None
                } else {
                    Some(i128::from_str(from).ok()? as _)
                };
                let from = if neg { from.map(|f| -f) } else { from };
                let to = if to.contains('.') {
                    Some(f32::from_str(to).ok()?)
                } else if to.is_empty() {
                    None
                } else {
                    Some(i128::from_str(to).ok()? as _)
                };
                Some(Self::NumericalRange {
                    from: from.map(Into::into),
                    to: to.map(Into::into),
                    verdict,
                    feedback: String::new().into(),
                })
            }
            "regex" => Some(Self::Regex {
                regex: crate::utils::regex::Regex::new(
                    value, //&format!("^{value}?")
                )
                .ok()?,
                verdict,
                feedback: String::new().into(),
            }),
            _ => None,
        }
    }
}

#[cfg_attr(feature = "typescript", wasm_bindgen::prelude::wasm_bindgen)]
impl Solutions {
    #[cfg(feature = "serde")]
    #[must_use]
    pub fn from_jstring(s: &str) -> Option<Self> {
        use crate::utils::Hexable;
        Self::from_hex(s).ok()
    }
    #[cfg(feature = "serde")]
    #[must_use]
    pub fn to_jstring(&self) -> Option<String> {
        use crate::utils::Hexable;
        self.as_hex_string().ok()
    }

    #[must_use]
    #[allow(clippy::missing_const_for_fn)]
    pub fn from_solutions(solutions: Box<[SolutionData]>) -> Self {
        Self(solutions)
    }

    #[must_use]
    pub fn to_solutions(&self) -> Box<[SolutionData]> {
        self.0.clone()
    }

    #[must_use]
    pub fn check_response(&self, response: &ProblemResponse) -> Option<ProblemFeedback> {
        self.check(response)
    }

    #[must_use]
    pub fn default_feedback(&self) -> ProblemFeedback {
        self.default()
    }
}

impl Solutions {
    #[inline]
    #[must_use]
    pub fn inner(&self) -> &[SolutionData] {
        &self.0
    }

    #[must_use]
    pub fn default(&self) -> ProblemFeedback {
        let mut solutions = SmallVec::new();
        let mut data = SmallVec::new();
        for sol in &self.0 {
            match sol {
                SolutionData::Solution { html, .. } => solutions.push(html.clone()),
                SolutionData::ChoiceBlock(ChoiceBlock {
                    multiple: false,
                    choices,
                    ..
                }) => data.push(CheckedResult::SingleChoice {
                    selected: None,
                    choices: choices
                        .iter()
                        .map(|c| BlockFeedback {
                            is_correct: c.correct,
                            verdict_str: c.verdict.clone(),
                            feedback: c.feedback.clone(),
                        })
                        .collect(),
                }),
                SolutionData::ChoiceBlock(ChoiceBlock { choices, .. }) => {
                    data.push(CheckedResult::MultipleChoice {
                        selected: choices.iter().map(|_| false).collect(),
                        choices: choices
                            .iter()
                            .map(|c| BlockFeedback {
                                is_correct: c.correct,
                                verdict_str: c.verdict.clone(),
                                feedback: c.feedback.clone(),
                            })
                            .collect(),
                    });
                }
                SolutionData::FillInSol(f) => {
                    let mut options = SmallVec::new();
                    for o in &f.opts {
                        match o {
                            FillInSolOption::Exact {
                                value,
                                verdict,
                                feedback,
                            } => options.push(FillinFeedback {
                                is_correct: *verdict,
                                feedback: feedback.clone(),
                                kind: FillinFeedbackKind::Exact(value.clone()),
                            }),
                            FillInSolOption::NumericalRange {
                                from,
                                to,
                                verdict,
                                feedback,
                            } => options.push(FillinFeedback {
                                is_correct: *verdict,
                                feedback: feedback.clone(),
                                kind: FillinFeedbackKind::NumRange {
                                    from: from.map(Into::into),
                                    to: to.map(Into::into),
                                },
                            }),
                            FillInSolOption::Regex {
                                regex,
                                verdict,
                                feedback,
                            } => options.push(FillinFeedback {
                                is_correct: *verdict,
                                feedback: feedback.clone(),
                                kind: FillinFeedbackKind::Regex(
                                    regex.as_str().to_string().into_boxed_str(),
                                ),
                            }),
                        }
                    }
                    data.push(CheckedResult::FillinSol {
                        matching: None,
                        options: SVec(options),
                        text: String::new(),
                    });
                }
            }
        }

        ProblemFeedback {
            correct: false,
            solutions: SVec(solutions),
            data: SVec(data),
            score_fraction: 0.0,
        }
    }

    #[must_use]
    #[allow(clippy::too_many_lines)]
    #[allow(clippy::cast_precision_loss)]
    pub fn check(&self, response: &ProblemResponse) -> Option<ProblemFeedback> {
        //println!("Here: {self:?}\n{response:?}");
        fn next_sol<'a>(
            solutions: &mut SmallVec<Box<str>, 1>,
            datas: &mut impl Iterator<Item = &'a SolutionData>,
        ) -> Option<&'a SolutionData> {
            loop {
                match datas.next() {
                    None => return None,
                    Some(SolutionData::Solution { html, .. }) => solutions.push(html.clone()),
                    Some(c) => return Some(c),
                }
            }
        }
        let mut correct = true;
        let mut pts: f32 = 0.0;
        let mut total: f32 = 0.0;
        let mut solutions = SmallVec::new();
        let mut data = SmallVec::new();
        let mut datas = self.0.iter();

        for response in &*response.responses {
            total += 1.0;
            let sol = next_sol(&mut solutions, &mut datas)?;
            match (response, sol) {
                (
                    ProblemResponseType::SingleChoice { value: selected },
                    SolutionData::ChoiceBlock(ChoiceBlock {
                        multiple: false,
                        choices,
                        ..
                    }),
                ) => data.push(CheckedResult::SingleChoice {
                    selected: *selected,
                    choices: choices
                        .iter()
                        .enumerate()
                        .map(
                            |(
                                i,
                                Choice {
                                    correct: cr,
                                    verdict,
                                    feedback,
                                },
                            )| {
                                if selected.is_some_and(|j| j as usize == i) {
                                    correct = correct && *cr;
                                    if *cr {
                                        pts += 1.0;
                                    }
                                }
                                BlockFeedback {
                                    is_correct: *cr,
                                    verdict_str: verdict.clone(),
                                    feedback: feedback.clone(),
                                }
                            },
                        )
                        .collect(),
                }),
                (
                    ProblemResponseType::MultipleChoice { value: selected },
                    SolutionData::ChoiceBlock(ChoiceBlock {
                        multiple: true,
                        choices,
                        ..
                    }),
                ) => {
                    if selected.len() != choices.len() {
                        return None;
                    }
                    let mut corrects = 0;
                    let mut falses = 0;
                    data.push(CheckedResult::MultipleChoice {
                        selected: selected.clone(),
                        choices: choices
                            .iter()
                            .enumerate()
                            .map(
                                |(
                                    i,
                                    Choice {
                                        correct: cr,
                                        verdict,
                                        feedback,
                                    },
                                )| {
                                    if *cr == selected[i] {
                                        corrects += 1;
                                    } else {
                                        falses += 1;
                                    }
                                    correct = correct && (selected[i] == *cr);
                                    BlockFeedback {
                                        is_correct: *cr,
                                        verdict_str: verdict.clone(),
                                        feedback: feedback.clone(),
                                    }
                                },
                            )
                            .collect(),
                    });
                    if selected.iter().any(|b| *b) {
                        pts += ((corrects as f32 - falses as f32) / choices.len() as f32).max(0.0);
                    }
                }
                (ProblemResponseType::Fillinsol { value: s }, SolutionData::FillInSol(f)) => {
                    let mut fill_correct = None;
                    let mut matching = None;
                    let mut options = SmallVec::new();
                    for (i, o) in f.opts.iter().enumerate() {
                        match o {
                            FillInSolOption::Exact {
                                value: string,
                                verdict,
                                feedback,
                            } => {
                                if fill_correct.is_none() && &**string == s.as_str() {
                                    if *verdict {
                                        pts += 1.0;
                                    }
                                    fill_correct = Some(*verdict);
                                    matching = Some(i);
                                }
                                options.push(FillinFeedback {
                                    is_correct: *verdict,
                                    feedback: feedback.clone(),
                                    kind: FillinFeedbackKind::Exact(string.clone()),
                                });
                            }
                            FillInSolOption::NumericalRange {
                                from,
                                to,
                                verdict,
                                feedback,
                            } => {
                                if fill_correct.is_none() {
                                    let num = if s.contains('.') {
                                        s.parse::<f32>().ok()
                                    } else {
                                        s.parse::<i32>().ok().map(|i| i as f32)
                                    };
                                    if let Some(f) = num
                                        && !from.is_some_and(|v| f < *v)
                                        && !to.is_some_and(|v| f > *v)
                                    {
                                        if *verdict {
                                            pts += 1.0;
                                        }
                                        fill_correct = Some(*verdict);
                                        matching = Some(i);
                                    }
                                }
                                options.push(FillinFeedback {
                                    is_correct: *verdict,
                                    feedback: feedback.clone(),
                                    kind: FillinFeedbackKind::NumRange {
                                        from: from.map(Into::into),
                                        to: to.map(Into::into),
                                    },
                                });
                            }
                            FillInSolOption::Regex {
                                regex,
                                verdict,
                                feedback,
                            } => {
                                if fill_correct.is_none() && regex.is_match(s) {
                                    if *verdict {
                                        pts += 1.0;
                                    }
                                    fill_correct = Some(*verdict);
                                    matching = Some(i);
                                }
                                options.push(FillinFeedback {
                                    is_correct: *verdict,
                                    feedback: feedback.clone(),
                                    kind: FillinFeedbackKind::Regex(
                                        regex.as_str().to_string().into_boxed_str(),
                                    ),
                                });
                            }
                        }
                    }
                    correct = correct && fill_correct.unwrap_or_default();
                    data.push(CheckedResult::FillinSol {
                        matching,
                        options: SVec(options),
                        text: s.clone(),
                    });
                }
                _ => return None,
            }
        }

        if next_sol(&mut solutions, &mut datas).is_some() {
            return None;
        }

        Some(ProblemFeedback {
            correct,
            solutions: SVec(solutions),
            data: SVec(data),
            score_fraction: pts / total,
        })
    }
}
