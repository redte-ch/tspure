use oxc_ast::ast::{
    BindingPattern, Expression, FormalParameters, FunctionBody, NewExpression, Statement, TSType,
};

pub(super) fn absurd_throw<'s, 'a>(
    params: &FormalParameters<'a>,
    body: Option<&'s FunctionBody<'a>>,
) -> Option<&'s Expression<'a>> {
    let [param] = params.items.as_slice() else {
        return None;
    };
    let takes_never = params.rest.is_none()
        && param.initializer.is_none()
        && matches!(param.pattern, BindingPattern::BindingIdentifier(_))
        && param
            .type_annotation
            .as_ref()
            .is_some_and(|it| matches!(it.type_annotation, TSType::TSNeverKeyword(_)));
    let body = body?;
    match (
        takes_never,
        body.directives.as_slice(),
        body.statements.as_slice(),
    ) {
        (true, [], [Statement::ThrowStatement(throw)]) => Some(&throw.argument),
        _ => None,
    }
}

pub(super) fn thrown_error<'s, 'a>(argument: &'s Expression<'a>) -> Option<&'s NewExpression<'a>> {
    match argument {
        Expression::NewExpression(it) if matches!(&it.callee, Expression::Identifier(callee) if callee.name == "Error") => {
            Some(it)
        }
        _ => None,
    }
}
