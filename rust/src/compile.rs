use crate::ast::{BinOp, Expr};
use crate::lambda::Term;

pub fn compile(expr: &Expr) -> Term {
    compile_in(expr, &mut Environment::default())
}

#[derive(Default)]
struct Environment {
    names: Vec<String>,
    tuple_shapes: Vec<Option<TupleShape>>,
}

#[derive(Clone, PartialEq, Eq)]
struct TupleShape(Vec<Option<TupleShape>>);

impl TupleShape {
    fn arity(&self) -> usize {
        self.0.len()
    }

    fn merge(&self, other: &Self) -> Option<Self> {
        if self.arity() != other.arity() {
            return None;
        }

        Some(TupleShape(
            self.0
                .iter()
                .zip(&other.0)
                .map(|(left, right)| match (left, right) {
                    (Some(left), Some(right)) => left.merge(right),
                    _ => None,
                })
                .collect(),
        ))
    }
}

impl Environment {
    fn bind(&mut self, name: &str, shape: Option<TupleShape>) {
        self.names.insert(0, name.to_owned());
        self.tuple_shapes.insert(0, shape);
    }

    fn unbind(&mut self) {
        self.names.remove(0);
        self.tuple_shapes.remove(0);
    }

    fn lookup(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|bound| bound == name)
    }

    fn shape_of(&self, name: &str) -> Option<TupleShape> {
        let index = self.lookup(name)?;
        self.tuple_shapes[index].clone()
    }
}

fn compile_in(expr: &Expr, env: &mut Environment) -> Term {
    match expr {
        Expr::Var(name) => {
            let index = env
                .lookup(name)
                .unwrap_or_else(|| panic!("error: unbound variable {name}"));
            Term::Var(index)
        }
        Expr::Nat(digits) => {
            let value = digits
                .parse::<usize>()
                .unwrap_or_else(|_| panic!("error: natural literal overflows: {digits}"));
            numeral(value)
        }
        Expr::True => boolean(true),
        Expr::False => boolean(false),
        Expr::LetFun {
            name,
            params,
            value,
            body,
            recursive,
        } => compile_let(name, params, value, body, *recursive, env),
        Expr::Tuple(items) => compile_tuple(items, env),
        Expr::If {
            cond,
            then_branch,
            else_branch,
            is_lazy,
        } => {
            let cond = compile_in(cond, env);
            if *is_lazy {
                // The dummy binder makes branches thunks and shifts outer indices.
                env.bind("\0dummy", None);
                let then_branch = compile_in(then_branch, env);
                let else_branch = compile_in(else_branch, env);
                env.unbind();

                apply(
                    apply(apply(cond, abs(then_branch)), abs(else_branch)),
                    identity(),
                )
            } else {
                apply(
                    apply(cond, compile_in(then_branch, env)),
                    compile_in(else_branch, env),
                )
            }
        }
        Expr::Nth { index, tuple } => {
            let shape = tuple_shape(tuple, env)
                .unwrap_or_else(|| panic!("error: cannot determine tuple arity for nth{index}"));
            let arity = shape.arity();
            if *index >= arity {
                panic!("error: nth{index} index out of bounds");
            }
            let selector = (0..arity).fold(Term::Var(arity - 1 - index), |body, _| abs(body));
            apply(compile_in(tuple, env), selector)
        }
        Expr::BinOp { op, lhs, rhs } => apply(
            apply(bin_op(*op), compile_in(lhs, env)),
            compile_in(rhs, env),
        ),
        Expr::Not(inner) => apply(close(not_()), compile_in(inner, env)),
        Expr::App { func, arg } => apply(compile_in(func, env), compile_in(arg, env)),
    }
}

fn compile_let(
    name: &str,
    params: &[String],
    value: &Expr,
    body: &Expr,
    recursive: bool,
    env: &mut Environment,
) -> Term {
    let body_arity = if params.is_empty() && !recursive {
        tuple_shape(value, env)
    } else {
        None
    };

    env.bind(name, body_arity);
    let compiled_body = compile_in(body, env);
    env.unbind();
    let body_function = abs(compiled_body);

    if recursive {
        env.bind(name, None);
        for param in params {
            env.bind(param, None);
        }
        let compiled_value = compile_in(value, env);
        for _ in params {
            env.unbind();
        }
        env.unbind();
        let value_function = params
            .iter()
            .rev()
            .fold(compiled_value, |term, _| abs(term));
        apply(body_function, apply(z_combinator(), abs(value_function)))
    } else {
        for param in params {
            env.bind(param, None);
        }
        let compiled_value = compile_in(value, env);
        for _ in params {
            env.unbind();
        }
        apply(
            body_function,
            params
                .iter()
                .rev()
                .fold(compiled_value, |term, _| abs(term)),
        )
    }
}

fn compile_tuple(items: &[Expr], env: &mut Environment) -> Term {
    let arity = items.len();
    let mut tuple_body = Term::Var(0); // The tuple's selector function.
    for index in 0..arity {
        tuple_body = apply(tuple_body, Term::Var(arity - index));
    }

    let core = (0..arity).fold(abs(tuple_body), |term, _| abs(term));
    items
        .iter()
        .fold(core, |term, item| apply(term, compile_in(item, env)))
}

fn tuple_shape(expr: &Expr, env: &Environment) -> Option<TupleShape> {
    match expr {
        Expr::Tuple(items) => Some(TupleShape(
            items.iter().map(|item| tuple_shape(item, env)).collect(),
        )),
        Expr::Var(name) => env.shape_of(name),
        Expr::If {
            then_branch,
            else_branch,
            ..
        } => {
            let then_shape = tuple_shape(then_branch, env)?;
            then_shape.merge(&tuple_shape(else_branch, env)?)
        }
        Expr::LetFun {
            name,
            params,
            value,
            body,
            recursive,
        } => {
            let shape = if params.is_empty() && !recursive {
                tuple_shape(value, env)
            } else {
                None
            };
            let mut nested = Environment {
                names: env.names.clone(),
                tuple_shapes: env.tuple_shapes.clone(),
            };
            nested.bind(name, shape);
            tuple_shape(body, &nested)
        }
        Expr::Nth { index, tuple } => tuple_shape(tuple, env)?.0.get(*index)?.clone(),
        _ => None,
    }
}

fn z_combinator() -> Term {
    let helper = || {
        lam(
            &["x"],
            call(
                Name("f"),
                vec![lam(&["v"], call(Name("x"), vec![Name("x"), Name("v")]))],
            ),
        )
    };
    close(lam(&["f"], call(helper(), vec![helper()])))
}

fn numeral(value: usize) -> Term {
    let mut body = Term::Var(0);
    for _ in 0..value {
        body = apply(Term::Var(1), body);
    }
    abs(abs(body))
}

fn boolean(value: bool) -> Term {
    if value {
        abs(abs(Term::Var(1)))
    } else {
        abs(abs(Term::Var(0)))
    }
}

fn identity() -> Term {
    abs(Term::Var(0))
}

fn bin_op(op: BinOp) -> Term {
    match op {
        BinOp::Or => close(or()),
        BinOp::Xor => close(xor()),
        BinOp::And => close(and()),
        BinOp::Add => close(plus()),
        BinOp::Sub => close(sub()),
        BinOp::Mul => close(mult()),
        BinOp::Eq => close(eq()),
        BinOp::Gt => close(gt()),
        BinOp::Lt => close(lt()),
    }
}

// A small named-lambda notation keeps the closed combinators readable.
enum Named {
    Var(&'static str),
    Abs(&'static str, Box<Named>),
    App(Box<Named>, Box<Named>),
}

use Named::{Abs as Lam, App as Call, Var as Name};

fn lam(names: &[&'static str], body: Named) -> Named {
    names
        .iter()
        .rev()
        .fold(body, |body, name| Lam(name, Box::new(body)))
}

fn call(func: Named, args: Vec<Named>) -> Named {
    args.into_iter()
        .fold(func, |func, arg| Call(Box::new(func), Box::new(arg)))
}

fn true_() -> Named {
    lam(&["x", "y"], Name("x"))
}

fn false_() -> Named {
    lam(&["x", "y"], Name("y"))
}

fn not_() -> Named {
    lam(&["b"], call(Name("b"), vec![false_(), true_()]))
}

fn and() -> Named {
    lam(&["a", "b"], call(Name("a"), vec![Name("b"), false_()]))
}

fn or() -> Named {
    lam(&["a", "b"], call(Name("a"), vec![true_(), Name("b")]))
}

fn xor() -> Named {
    lam(
        &["a", "b"],
        call(
            Name("a"),
            vec![Call(Box::new(not_()), Box::new(Name("b"))), Name("b")],
        ),
    )
}

fn iszero() -> Named {
    lam(
        &["n"],
        call(Name("n"), vec![lam(&["_"], false_()), true_()]),
    )
}

fn pred() -> Named {
    lam(
        &["n", "f", "x"],
        call(
            Name("n"),
            vec![
                lam(
                    &["g", "h"],
                    Call(
                        Box::new(Name("h")),
                        Box::new(Call(Box::new(Name("g")), Box::new(Name("f")))),
                    ),
                ),
                lam(&["u"], Name("x")),
                lam(&["u"], Name("u")),
            ],
        ),
    )
}

fn sub() -> Named {
    lam(&["m", "n"], call(Name("n"), vec![pred(), Name("m")]))
}

fn plus() -> Named {
    lam(
        &["m", "n", "f", "x"],
        call(
            Name("m"),
            vec![Name("f"), call(Name("n"), vec![Name("f"), Name("x")])],
        ),
    )
}

fn mult() -> Named {
    lam(
        &["m", "n", "f"],
        call(Name("m"), vec![call(Name("n"), vec![Name("f")])]),
    )
}

fn eq() -> Named {
    lam(
        &["m", "n"],
        call(
            and(),
            vec![
                call(iszero(), vec![call(sub(), vec![Name("m"), Name("n")])]),
                call(iszero(), vec![call(sub(), vec![Name("n"), Name("m")])]),
            ],
        ),
    )
}

fn gt() -> Named {
    lam(
        &["m", "n"],
        call(
            not_(),
            vec![call(
                iszero(),
                vec![call(sub(), vec![Name("m"), Name("n")])],
            )],
        ),
    )
}

fn lt() -> Named {
    lam(
        &["m", "n"],
        call(
            not_(),
            vec![call(
                iszero(),
                vec![call(sub(), vec![Name("n"), Name("m")])],
            )],
        ),
    )
}

fn close(term: Named) -> Term {
    fn resolve(term: &Named, env: &mut Vec<&'static str>) -> Term {
        match term {
            Name(name) => Term::Var(
                env.iter()
                    .position(|bound| bound == name)
                    .unwrap_or_else(|| panic!("unbound name in compiler combinator: {name}")),
            ),
            Lam(name, body) => {
                env.insert(0, name);
                let result = abs(resolve(body, env));
                env.remove(0);
                result
            }
            Call(func, arg) => apply(resolve(func, env), resolve(arg, env)),
        }
    }

    resolve(&term, &mut Vec::new())
}

fn abs(body: Term) -> Term {
    Term::Abs(Box::new(body))
}

fn apply(func: Term, arg: Term) -> Term {
    Term::App(Box::new(func), Box::new(arg))
}
