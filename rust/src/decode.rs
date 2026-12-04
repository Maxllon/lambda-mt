use crate::lambda::Term;

pub fn decode(term: &Term, ty: &str) -> Result<String, String> {
    let ty = ty.trim();

    if ty.contains(',') {
        let types: Vec<_> = ty.split(',').map(str::trim).collect();
        if types.iter().any(|ty| ty.is_empty()) {
            return Err("invalid tuple type".to_string());
        }

        let values = tuple_items(term, types.len())?;

        let decoded = values
            .iter()
            .zip(types.iter())
            .map(|(value, ty)| decode(value, ty))
            .collect::<Result<Vec<_>, _>>()?;
        return Ok(format!("({})", decoded.join(", ")));
    }

    match ty {
        "Nat" => Ok(lambda_to_int(term)?.to_string()),
        "Bool" => lambda_to_bool(term).map(|value| value.to_string()),
        _ => Err(format!("unknown type {ty}")),
    }
}

fn tuple_items(term: &Term, arity: usize) -> Result<Vec<Term>, String> {
    if arity < 2 || !matches!(term, Term::Abs(_)) {
        return Err("term is not a Church tuple".to_string());
    }

    (0..arity)
        .map(|index| {
            let selector = (0..arity).fold(Term::Var(arity - 1 - index), |body, _| {
                Term::Abs(Box::new(body))
            });
            let selected = Term::App(Box::new(term.clone()), Box::new(selector));
            Ok(crate::reduce::normalize(&selected))
        })
        .collect()
}

fn lambda_to_int(term: &Term) -> Result<usize, String> {
    let body = match term {
        Term::Abs(body) => match &**body {
            Term::Abs(body) => body,
            _ => return Err("term is not a Church numeral".to_string()),
        },
        _ => return Err("term is not a Church numeral".to_string()),
    };

    let mut value = 0;
    let mut current = body.as_ref();

    loop {
        match current {
            Term::Var(0) => return Ok(value),
            Term::App(func, next) if matches!(&**func, Term::Var(1)) => {
                value = value
                    .checked_add(1)
                    .ok_or_else(|| "Church numeral is too large".to_string())?;
                current = next.as_ref();
            }
            _ => return Err("term is not a Church numeral".to_string()),
        }
    }
}

fn lambda_to_bool(term: &Term) -> Result<bool, String> {
    match term {
        Term::Abs(first) => match &**first {
            Term::Abs(second) => match &**second {
                Term::Var(1) => Ok(true),
                Term::Var(0) => Ok(false),
                _ => Err("term is not a Church boolean".to_string()),
            },
            _ => Err("term is not a Church boolean".to_string()),
        },
        _ => Err("term is not a Church boolean".to_string()),
    }
}
