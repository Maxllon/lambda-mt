use crate::lambda::Term;

pub const FUEL: usize = 10_000_000;

pub fn normalize(term: &Term) -> Term {
    let mut fuel = FUEL;
    // Evaluate applications using weak CBV first. In particular, do not reduce
    // under a lambda while a recursive function is being constructed: doing so
    // eagerly unfolds the delayed self-application in the Z combinator. Once
    // evaluation produces the result value, normalize that value fully so
    // Church numerals, booleans, and tuples can be decoded.
    let value = evaluate_cbv(term, &mut fuel);
    normalize_with_fuel(&value, &mut fuel)
}

fn evaluate_cbv(term: &Term, fuel: &mut usize) -> Term {
    match term {
        Term::Var(index) => Term::Var(*index),
        Term::Abs(_) => term.clone(),
        Term::App(func, arg) => {
            let func = evaluate_cbv(func, fuel);
            let arg = evaluate_cbv(arg, fuel);

            match func {
                // This pass computes the program's value. Unlike the final
                // normalizer below, beta reduction here is CBV.
                Term::Abs(body) if is_value(&arg) => {
                    consume_fuel(fuel);
                    evaluate_cbv(&substitute(&body, &arg), fuel)
                }
                _ => Term::App(Box::new(func), Box::new(arg)),
            }
        }
    }
}

fn normalize_with_fuel(term: &Term, fuel: &mut usize) -> Term {
    match term {
        Term::Var(index) => Term::Var(*index),
        Term::Abs(body) => Term::Abs(Box::new(normalize_with_fuel(body, fuel))),
        Term::App(func, arg) => {
            let func = normalize_with_fuel(func, fuel);
            let arg = normalize_with_fuel(arg, fuel);

            match func {
                // Once the CBV result is known, reduce to full normal form.
                // A beta-redex can have a non-value argument here; for
                // example, PLUS leaves f (f x) as an argument under lambdas.
                Term::Abs(body) => {
                    consume_fuel(fuel);
                    normalize_with_fuel(&substitute(&body, &arg), fuel)
                }
                _ => Term::App(Box::new(func), Box::new(arg)),
            }
        }
    }
}

fn consume_fuel(fuel: &mut usize) {
    if *fuel == 0 {
        panic!("reduction exceeded fuel limit");
    }
    *fuel -= 1;
}

fn is_value(term: &Term) -> bool {
    matches!(term, Term::Var(_) | Term::Abs(_))
}

// Substitute for the variable bound by the surrounding abstraction.
fn substitute(term: &Term, replacement: &Term) -> Term {
    fn go(term: &Term, replacement: &Term, depth: usize) -> Term {
        match term {
            Term::Var(index) if *index == depth => shift(replacement, depth, 0),
            Term::Var(index) if *index > depth => Term::Var(index - 1),
            Term::Var(index) => Term::Var(*index),
            Term::Abs(body) => Term::Abs(Box::new(go(body, replacement, depth + 1))),
            Term::App(func, arg) => Term::App(
                Box::new(go(func, replacement, depth)),
                Box::new(go(arg, replacement, depth)),
            ),
        }
    }

    go(term, replacement, 0)
}

// Lift indices that refer outside the current binder depth.
fn shift(term: &Term, amount: usize, cutoff: usize) -> Term {
    match term {
        Term::Var(index) if *index >= cutoff => Term::Var(index + amount),
        Term::Var(index) => Term::Var(*index),
        Term::Abs(body) => Term::Abs(Box::new(shift(body, amount, cutoff + 1))),
        Term::App(func, arg) => Term::App(
            Box::new(shift(func, amount, cutoff)),
            Box::new(shift(arg, amount, cutoff)),
        ),
    }
}
