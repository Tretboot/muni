//! The syntax tree, before names and units are resolved.

use crate::diag::Span;
use crate::rational::Rat;
use crate::units::Dim;

#[derive(Clone, Debug, PartialEq)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum Expr {
    Number(Rat, Dim, Span),
    Ref(Name),
    Neg(Box<Expr>, Span),
    Bin(Box<Expr>, char, Box<Expr>),
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Number(_, _, s) | Expr::Neg(_, s) => *s,
            Expr::Ref(n) => n.span,
            Expr::Bin(a, _, b) => a.span().to(b.span()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelOp {
    Ge,
    Gt,
    Le,
    Lt,
    Eq,
}

#[derive(Clone, Debug)]
pub struct Compare {
    pub left: Expr,
    pub op: RelOp,
    pub right: Expr,
}

impl Compare {
    pub fn span(&self) -> Span {
        self.left.span().to(self.right.span())
    }
}

#[derive(Clone, Debug)]
pub struct Range {
    pub lo: Expr,
    pub hi: Expr,
}

#[derive(Clone, Debug)]
pub enum Trigger {
    Compare(Compare),
    /// `signal is sensed with "phrase"`
    Cue { signal: Name, phrase: String, span: Span },
}

#[derive(Clone, Debug)]
pub struct Intend {
    pub manner: Option<Name>,
    pub action: Name,
    pub args: Option<Vec<Expr>>,
}

#[derive(Clone, Debug)]
pub struct When {
    pub triggers: Vec<Trigger>,
    pub intends: Vec<Intend>,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectOp {
    Set,
    Add,
    Sub,
}

#[derive(Clone, Debug)]
pub struct Effect {
    pub target: Name,
    pub op: EffectOp,
    pub value: Expr,
}

#[derive(Clone, Debug)]
pub struct Param {
    pub name: Name,
    pub ty: Name,
    pub range: Range,
}

#[derive(Clone, Debug)]
pub struct Assert {
    pub claim: Compare,
    pub when: Vec<Compare>,
}

#[derive(Clone, Debug)]
pub enum Item {
    State(Name),
    Intent(Name),
    Tick(Expr),
    Confidence(Expr),
    Sense { name: Name, ty: Name, range: Range, drift: Option<Expr> },
    Var { name: Name, ty: Name, range: Option<Range>, init: Expr },
    Start(Vec<Compare>),
    Action { reflex: bool, name: Name, params: Vec<Param>, intent: Option<Name>, requires: Vec<Compare>, effects: Vec<Effect> },
    Fallback(Name),
    Perceive { name: Name, rules: Vec<When> },
    Symbol { name: Name, trials: Option<u64>, rules: Vec<When>, span: Span },
    Invariant { name: Name, asserts: Vec<Assert> },
    Goal { name: Name, prefers: Vec<Compare> },
}

#[derive(Clone, Debug)]
pub struct Agent {
    pub name: Name,
    pub items: Vec<(Item, Span)>,
    /// Position of the closing brace.
    pub close: Span,
}

#[derive(Clone, Debug)]
pub struct Const {
    pub name: Name,
    pub ty: Option<Name>,
    pub value: Expr,
}

#[derive(Clone, Debug, Default)]
pub struct File {
    pub consts: Vec<Const>,
    pub agents: Vec<Agent>,
}
