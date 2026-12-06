//! Scalar terms: the right-hand side of an index-notation definition.

use super::affine::{Affine, IndexVar, Sym};
use std::collections::{BTreeSet, HashMap};
use std::ops;

/// A tensor value of a [`Region`](super::Region).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ValueId(pub(crate) u32);

/// A runtime f32 parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ScalarParam(pub(crate) u32);

impl ScalarParam {
    /// Position among the region's scalar parameters, in creation order.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnaryOp {
    Neg,
    Abs,
    Exp,
    Log,
    Sqrt,
    Recip,
    Sin,
    Cos,
    /// Numerically stable hyperbolic tangent. Large `|x|` saturates to ±1.
    Tanh,
    /// Numerically stable logistic sigmoid. Large positive `x` saturates to 1
    /// and large negative `x` to 0.
    Sigmoid,
    /// The argument's value, rounded to f32 on its own: a product here does not
    /// contract with the operation that reads it, as when it was stored between them,
    /// a quotient stays a division, as when its divisor was only known at run time,
    /// and a function of a function is not simplified, as `log(exp(x))` into `x`.
    Round,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Min,
    Max,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReduceOp {
    Sum,
    Max,
    Min,
}

/// The association in which a reduction combines its terms.
///
/// Part of the term, because floating-point combination is not associative: two
/// reductions with the same terms in different orders are different terms. A schedule
/// must realize the order a reduction names; changing it is
/// [`Exactness::ReductionOrder`](super::Exactness::ReductionOrder).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ReduceOrder {
    /// One accumulator, from the identity, in ascending index order.
    #[default]
    Sequential,
    /// `lanes` partial reductions, then a pairwise tree over them.
    ///
    /// Lane `l` owns indices `l, l + lanes, l + 2·lanes, …`, dealt round-robin over
    /// `accumulators` accumulators that each start from the identity; its partial is
    /// the left fold of its accumulators. The tree then combines partial `l` with
    /// partial `l + s` for `s = lanes/2, lanes/4, …, 1`. `lanes` is a power of two.
    Lanes { lanes: u32, accumulators: u32 },
}

impl ReduceOp {
    #[must_use]
    pub const fn identity(self) -> f32 {
        match self {
            Self::Sum => 0.0,
            Self::Max => f32::NEG_INFINITY,
            Self::Min => f32::INFINITY,
        }
    }

    #[must_use]
    pub fn combine(self, acc: f32, term: f32) -> f32 {
        match self {
            Self::Sum => acc + term,
            Self::Max => acc.max(term),
            Self::Min => acc.min(term),
        }
    }
}

/// Comparison of two affine expressions in a [`Term::Select`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CmpOp {
    Lt,
    Le,
    Eq,
    Ne,
}

impl CmpOp {
    #[must_use]
    pub const fn holds(self, lhs: i64, rhs: i64) -> bool {
        match self {
            Self::Lt => lhs < rhs,
            Self::Le => lhs <= rhs,
            Self::Eq => lhs == rhs,
            Self::Ne => lhs != rhs,
        }
    }
}

/// An f32 scalar expression over index variables.
///
/// The tree is the evaluation order: floating-point arithmetic is not associative, so
/// `a + (b + c)` and `(a + b) + c` are different terms.
#[derive(Debug, Clone, PartialEq)]
pub enum Term {
    Lit(f32),
    Scalar(ScalarParam),
    /// An affine index converted to f32.
    IndexValue(Affine),
    Read {
        value: ValueId,
        index: Vec<Affine>,
    },
    Unary {
        op: UnaryOp,
        arg: Box<Self>,
    },
    Binary {
        op: BinaryOp,
        lhs: Box<Self>,
        rhs: Box<Self>,
    },
    /// `lhs cmp rhs ? then : otherwise`. Only the taken branch is evaluated.
    Select {
        lhs: Affine,
        cmp: CmpOp,
        rhs: Affine,
        then: Box<Self>,
        otherwise: Box<Self>,
    },
    /// `op` over `body` for `index` in `0..extent`, combined in `order`.
    Reduce {
        op: ReduceOp,
        index: IndexVar,
        extent: u32,
        order: ReduceOrder,
        body: Box<Self>,
    },
}

/// A subterm that does not depend on some index bound around it.
#[derive(Debug, Clone, PartialEq)]
pub struct Invariant<'a> {
    pub term: &'a Term,
    /// The indices it depends on. Every other enclosing index can vary without
    /// changing its value, so it can be computed once outside their loops.
    pub free: BTreeSet<IndexVar>,
}

impl Term {
    #[must_use]
    pub const fn lit(value: f32) -> Self {
        Self::Lit(value)
    }

    #[must_use]
    pub const fn scalar(param: ScalarParam) -> Self {
        Self::Scalar(param)
    }

    /// Argument `n` of an operation's element-wise term, such as a
    /// [`Map`](super::Map) body.
    #[must_use]
    pub const fn arg(n: usize) -> Self {
        Self::Read {
            value: ValueId(n as u32),
            index: Vec::new(),
        }
    }

    pub fn index_value(index: impl Into<Affine>) -> Self {
        Self::IndexValue(index.into())
    }

    pub fn read<A: Into<Affine>>(value: ValueId, index: impl IntoIterator<Item = A>) -> Self {
        Self::Read {
            value,
            index: index.into_iter().map(Into::into).collect(),
        }
    }

    #[must_use]
    pub fn unary(op: UnaryOp, arg: Self) -> Self {
        Self::Unary { op, arg: Box::new(arg) }
    }

    #[must_use]
    pub fn binary(op: BinaryOp, lhs: Self, rhs: Self) -> Self {
        Self::Binary {
            op,
            lhs: Box::new(lhs),
            rhs: Box::new(rhs),
        }
    }

    pub fn select(lhs: impl Into<Affine>, cmp: CmpOp, rhs: impl Into<Affine>, then: Self, otherwise: Self) -> Self {
        Self::Select {
            lhs: lhs.into(),
            cmp,
            rhs: rhs.into(),
            then: Box::new(then),
            otherwise: Box::new(otherwise),
        }
    }

    /// A [`ReduceOrder::Sequential`] reduction.
    #[must_use]
    pub fn reduce(op: ReduceOp, index: IndexVar, extent: u32, body: Self) -> Self {
        Self::reduce_in(op, ReduceOrder::Sequential, index, extent, body)
    }

    #[must_use]
    pub fn reduce_in(op: ReduceOp, order: ReduceOrder, index: IndexVar, extent: u32, body: Self) -> Self {
        Self::Reduce {
            op,
            index,
            extent,
            order,
            body: Box::new(body),
        }
    }

    #[must_use]
    pub fn sum(index: IndexVar, extent: u32, body: Self) -> Self {
        Self::reduce(ReduceOp::Sum, index, extent, body)
    }

    #[must_use]
    pub fn min(self, rhs: Self) -> Self {
        Self::binary(BinaryOp::Min, self, rhs)
    }

    #[must_use]
    pub fn max(self, rhs: Self) -> Self {
        Self::binary(BinaryOp::Max, self, rhs)
    }

    #[must_use]
    pub fn abs(self) -> Self {
        Self::unary(UnaryOp::Abs, self)
    }

    #[must_use]
    pub fn exp(self) -> Self {
        Self::unary(UnaryOp::Exp, self)
    }

    #[must_use]
    pub fn log(self) -> Self {
        Self::unary(UnaryOp::Log, self)
    }

    #[must_use]
    pub fn sqrt(self) -> Self {
        Self::unary(UnaryOp::Sqrt, self)
    }

    #[must_use]
    pub fn recip(self) -> Self {
        Self::unary(UnaryOp::Recip, self)
    }

    #[must_use]
    pub fn sin(self) -> Self {
        Self::unary(UnaryOp::Sin, self)
    }

    #[must_use]
    pub fn cos(self) -> Self {
        Self::unary(UnaryOp::Cos, self)
    }

    #[must_use]
    pub fn tanh(self) -> Self {
        Self::unary(UnaryOp::Tanh, self)
    }

    #[must_use]
    pub fn sigmoid(self) -> Self {
        Self::unary(UnaryOp::Sigmoid, self)
    }

    /// Index variables mentioned outside any reduction that binds them.
    #[must_use]
    pub fn free_indices(&self) -> BTreeSet<IndexVar> {
        let mut free = BTreeSet::new();
        self.collect_free(&mut Vec::new(), &mut free);
        free
    }

    fn collect_free(&self, bound: &mut Vec<IndexVar>, free: &mut BTreeSet<IndexVar>) {
        let note = |a: &Affine, bound: &[IndexVar], free: &mut BTreeSet<IndexVar>| {
            free.extend(a.indices().filter(|v| !bound.contains(v)));
        };
        match self {
            Self::Lit(_) | Self::Scalar(_) => {}
            Self::IndexValue(a) => note(a, bound, free),
            Self::Read { index, .. } => index.iter().for_each(|a| note(a, bound, free)),
            Self::Unary { arg, .. } => arg.collect_free(bound, free),
            Self::Binary { lhs, rhs, .. } => {
                lhs.collect_free(bound, free);
                rhs.collect_free(bound, free);
            }
            Self::Select {
                lhs,
                rhs,
                then,
                otherwise,
                ..
            } => {
                note(lhs, bound, free);
                note(rhs, bound, free);
                then.collect_free(bound, free);
                otherwise.collect_free(bound, free);
            }
            Self::Reduce { index, body, .. } => {
                bound.push(*index);
                body.collect_free(bound, free);
                bound.pop();
            }
        }
    }

    /// Distinct reduction binders, in order of first appearance.
    #[must_use]
    pub fn binders(&self) -> Vec<IndexVar> {
        let mut out = Vec::new();
        self.visit(&mut |t| {
            if let Self::Reduce { index, .. } = t {
                if !out.contains(index) {
                    out.push(*index);
                }
            }
        });
        out
    }

    /// Reductions not nested in another reduction, in evaluation order.
    #[must_use]
    pub fn reductions(&self) -> Vec<&Self> {
        let mut out = Vec::new();
        self.collect_reductions(&mut out);
        out
    }

    fn collect_reductions<'a>(&'a self, out: &mut Vec<&'a Self>) {
        match self {
            Self::Reduce { .. } => out.push(self),
            _ => self.for_each_child(&mut |c| c.collect_reductions(out)),
        }
    }

    /// Calls `f` with the order of every reduction, nested ones too.
    pub(crate) fn for_each_reduction(&self, f: &mut dyn FnMut(ReduceOrder)) {
        self.visit(&mut |t| {
            if let Self::Reduce { order, .. } = t {
                f(*order);
            }
        });
    }

    /// Whether a sum or difference somewhere in the term has an operand that is a
    /// product, or a negated one, it does not round. A compiler that contracts may
    /// fuse such a pair into one rounding.
    #[must_use]
    pub fn adds_unrounded_product(&self) -> bool {
        fn product(t: &Term) -> bool {
            match t {
                Term::Binary { op: BinaryOp::Mul, .. } => true,
                Term::Unary { op: UnaryOp::Neg, arg } => product(arg),
                _ => false,
            }
        }
        let mut found = false;
        self.visit(&mut |t| {
            if let Self::Binary {
                op: BinaryOp::Add | BinaryOp::Sub,
                lhs,
                rhs,
            } = t
            {
                found |= product(lhs) || product(rhs);
            }
        });
        found
    }

    /// Calls `f` for every read, in evaluation order.
    pub fn for_each_read(&self, f: &mut dyn FnMut(ValueId, &[Affine])) {
        self.visit(&mut |t| {
            if let Self::Read { value, index } = t {
                f(*value, index);
            }
        });
    }

    /// Structural equality up to consistent renaming of reduction binders.
    #[must_use]
    pub fn alpha_eq(&self, other: &Self) -> bool {
        alpha_eq(self, other, &mut Vec::new())
    }

    /// Maximal subterms that do not depend on every index bound around them.
    ///
    /// `domain` holds the indices bound outside the term, usually the domain of the
    /// definition it belongs to. Loads, literals and parameters are not reported: they
    /// are cheaper to repeat than to hoist. A reported term's own subterms may be
    /// invariant with respect to more indices; call again on it with its `free` set.
    #[must_use]
    pub fn invariants(&self, domain: &[IndexVar]) -> Vec<Invariant<'_>> {
        let mut out = Vec::new();
        let mut bound = domain.to_vec();
        self.collect_invariants(&mut bound, &mut out);
        out
    }

    fn collect_invariants<'a>(&'a self, bound: &mut Vec<IndexVar>, out: &mut Vec<Invariant<'a>>) {
        let trivial = matches!(
            self,
            Self::Lit(_) | Self::Scalar(_) | Self::IndexValue(_) | Self::Read { .. }
        );
        let free = self.free_indices();
        if !trivial && bound.iter().any(|v| !free.contains(v)) {
            out.push(Invariant { term: self, free });
            return;
        }
        match self {
            Self::Reduce { index, body, .. } => {
                bound.push(*index);
                body.collect_invariants(bound, out);
                bound.pop();
            }
            _ => self.for_each_child(&mut |c| c.collect_invariants(bound, out)),
        }
    }

    pub(crate) fn for_each_child<'a>(&'a self, f: &mut dyn FnMut(&'a Self)) {
        match self {
            Self::Lit(_) | Self::Scalar(_) | Self::IndexValue(_) | Self::Read { .. } => {}
            Self::Unary { arg, .. } => f(arg),
            Self::Binary { lhs, rhs, .. } => {
                f(lhs);
                f(rhs);
            }
            Self::Select { then, otherwise, .. } => {
                f(then);
                f(otherwise);
            }
            Self::Reduce { body, .. } => f(body),
        }
    }

    fn visit<'a>(&'a self, f: &mut dyn FnMut(&'a Self)) {
        f(self);
        self.for_each_child(&mut |c| c.visit(f));
    }

    /// Rebuilds every child with `f`, keeping this node.
    pub(crate) fn map_children(self, f: &mut dyn FnMut(Self) -> Self) -> Self {
        match self {
            leaf @ (Self::Lit(_) | Self::Scalar(_) | Self::IndexValue(_) | Self::Read { .. }) => leaf,
            Self::Unary { op, arg } => Self::Unary {
                op,
                arg: Box::new(f(*arg)),
            },
            Self::Binary { op, lhs, rhs } => Self::Binary {
                op,
                lhs: Box::new(f(*lhs)),
                rhs: Box::new(f(*rhs)),
            },
            Self::Select {
                lhs,
                cmp,
                rhs,
                then,
                otherwise,
            } => Self::Select {
                lhs,
                cmp,
                rhs,
                then: Box::new(f(*then)),
                otherwise: Box::new(f(*otherwise)),
            },
            Self::Reduce {
                op,
                index,
                extent,
                order,
                body,
            } => Self::Reduce {
                op,
                index,
                extent,
                order,
                body: Box::new(f(*body)),
            },
        }
    }

    /// Replaces every read, innermost first, with `f(value, index)`.
    pub(crate) fn map_reads(self, f: &mut dyn FnMut(ValueId, Vec<Affine>) -> Self) -> Self {
        match self.map_children(&mut |c| c.map_reads(&mut *f)) {
            Self::Read { value, index } => f(value, index),
            other => other,
        }
    }

    /// Renames every symbol, scalar and read value; for moving a term between regions.
    pub(crate) fn rename(
        &self,
        sym: &dyn Fn(Sym) -> Sym,
        scalar: &dyn Fn(ScalarParam) -> ScalarParam,
        value: &dyn Fn(ValueId) -> ValueId,
    ) -> Self {
        let go = |t: &Self| t.rename(sym, scalar, value);
        match self {
            Self::Lit(_) => self.clone(),
            Self::Scalar(s) => Self::Scalar(scalar(*s)),
            Self::IndexValue(a) => Self::IndexValue(a.rename(sym)),
            Self::Read { value: v, index } => Self::Read {
                value: value(*v),
                index: index.iter().map(|a| a.rename(sym)).collect(),
            },
            Self::Unary { op, arg } => Self::unary(*op, go(arg)),
            Self::Binary { op, lhs, rhs } => Self::binary(*op, go(lhs), go(rhs)),
            Self::Select {
                lhs,
                cmp,
                rhs,
                then,
                otherwise,
            } => Self::select(lhs.rename(sym), *cmp, rhs.rename(sym), go(then), go(otherwise)),
            Self::Reduce {
                op,
                index,
                extent,
                order,
                body,
            } => {
                let Sym::Index(index) = sym(Sym::Index(*index)) else {
                    unreachable!("an index variable renames to an index variable")
                };
                Self::reduce_in(*op, *order, index, *extent, go(body))
            }
        }
    }

    /// Substitutes free indices through `free`, and renames reduction binders through
    /// `binders`. The caller keeps the two disjoint so no binder captures a free index.
    pub(crate) fn instantiate(
        &self,
        free: &dyn Fn(IndexVar) -> Option<Affine>,
        binders: &HashMap<IndexVar, IndexVar>,
    ) -> Self {
        let map = |v: IndexVar| binders.get(&v).map(|&b| Affine::from(b)).or_else(|| free(v));
        let affine = |a: &Affine| a.substitute(&map);
        match self {
            Self::Lit(_) | Self::Scalar(_) => self.clone(),
            Self::IndexValue(a) => Self::IndexValue(affine(a)),
            Self::Read { value, index } => Self::Read {
                value: *value,
                index: index.iter().map(affine).collect(),
            },
            Self::Unary { op, arg } => Self::unary(*op, arg.instantiate(free, binders)),
            Self::Binary { op, lhs, rhs } => {
                Self::binary(*op, lhs.instantiate(free, binders), rhs.instantiate(free, binders))
            }
            Self::Select {
                lhs,
                cmp,
                rhs,
                then,
                otherwise,
            } => Self::select(
                affine(lhs),
                *cmp,
                affine(rhs),
                then.instantiate(free, binders),
                otherwise.instantiate(free, binders),
            ),
            Self::Reduce {
                op,
                index,
                extent,
                order,
                body,
            } => Self::reduce_in(
                *op,
                *order,
                binders.get(index).copied().unwrap_or(*index),
                *extent,
                body.instantiate(free, binders),
            ),
        }
    }
}

/// `pairs` holds the binders in scope, innermost last, as `(a's binder, b's binder)`.
fn alpha_eq(a: &Term, b: &Term, pairs: &mut Vec<(IndexVar, IndexVar)>) -> bool {
    match (a, b) {
        (Term::Lit(x), Term::Lit(y)) => x.to_bits() == y.to_bits(),
        (Term::Scalar(x), Term::Scalar(y)) => x == y,
        (Term::IndexValue(x), Term::IndexValue(y)) => affine_alpha_eq(x, y, pairs),
        (Term::Read { value: v, index: x }, Term::Read { value: w, index: y }) => {
            v == w && x.len() == y.len() && x.iter().zip(y).all(|(x, y)| affine_alpha_eq(x, y, pairs))
        }
        (Term::Unary { op: p, arg: x }, Term::Unary { op: q, arg: y }) => p == q && alpha_eq(x, y, pairs),
        (
            Term::Binary {
                op: p,
                lhs: x0,
                rhs: x1,
            },
            Term::Binary {
                op: q,
                lhs: y0,
                rhs: y1,
            },
        ) => p == q && alpha_eq(x0, y0, pairs) && alpha_eq(x1, y1, pairs),
        (
            Term::Select {
                lhs: xl,
                cmp: p,
                rhs: xr,
                then: xt,
                otherwise: xo,
            },
            Term::Select {
                lhs: yl,
                cmp: q,
                rhs: yr,
                then: yt,
                otherwise: yo,
            },
        ) => {
            p == q
                && affine_alpha_eq(xl, yl, pairs)
                && affine_alpha_eq(xr, yr, pairs)
                && alpha_eq(xt, yt, pairs)
                && alpha_eq(xo, yo, pairs)
        }
        (
            Term::Reduce {
                op: p,
                index: x,
                extent: m,
                order: s,
                body: xb,
            },
            Term::Reduce {
                op: q,
                index: y,
                extent: n,
                order: t,
                body: yb,
            },
        ) => {
            if p != q || m != n || s != t {
                return false;
            }
            pairs.push((*x, *y));
            let equal = alpha_eq(xb, yb, pairs);
            pairs.pop();
            equal
        }
        _ => false,
    }
}

fn affine_alpha_eq(a: &Affine, b: &Affine, pairs: &[(IndexVar, IndexVar)]) -> bool {
    if a.constant_term() != b.constant_term() || a.terms().len() != b.terms().len() {
        return false;
    }
    let mut mapped = Vec::with_capacity(a.terms().len());
    for &(sym, coefficient) in a.terms() {
        let sym = match sym {
            Sym::Index(v) => match pairs.iter().rev().find(|(x, _)| *x == v) {
                Some(&(_, w)) => Sym::Index(w),
                None if pairs.iter().any(|&(_, w)| w == v) => return false,
                None => sym,
            },
            Sym::Param(_) => sym,
        };
        mapped.push((sym, coefficient));
    }
    mapped.sort_unstable_by_key(|&(sym, _)| sym);
    mapped == b.terms()
}

impl ops::Add for Term {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::binary(BinaryOp::Add, self, rhs)
    }
}

impl ops::Sub for Term {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self::binary(BinaryOp::Sub, self, rhs)
    }
}

impl ops::Mul for Term {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self::binary(BinaryOp::Mul, self, rhs)
    }
}

impl ops::Div for Term {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        Self::binary(BinaryOp::Div, self, rhs)
    }
}

impl ops::Neg for Term {
    type Output = Self;

    fn neg(self) -> Self {
        Self::unary(UnaryOp::Neg, self)
    }
}
