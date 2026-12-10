use std::collections::HashSet;

use oxc_ast::ast::{
    BindingPattern, Declaration, Program, PropertyKey, Statement, TSSignature, TSType,
    TSTypeAliasDeclaration, TSTypeName, TSTypeOperatorOperator, VariableDeclaration,
    VariableDeclarationKind,
};

pub(super) fn is_private_unique_symbol(declaration: &VariableDeclaration) -> bool {
    declaration.declare
        && declaration.kind == VariableDeclarationKind::Const
        && !declaration.declarations.is_empty()
        && declaration.declarations.iter().all(|declarator| {
            declarator.init.is_none()
                && matches!(declarator.id, BindingPattern::BindingIdentifier(_))
                && declarator
                    .type_annotation
                    .as_ref()
                    .is_some_and(|it| is_unique_symbol(&it.type_annotation))
        })
}

fn is_unique_symbol(annotation: &TSType) -> bool {
    matches!(
        annotation,
        TSType::TSTypeOperatorType(operator)
            if operator.operator == TSTypeOperatorOperator::Unique
                && matches!(operator.type_annotation, TSType::TSSymbolKeyword(_))
    )
}

pub(super) fn brands(program: &Program) -> HashSet<String> {
    let symbols: HashSet<&str> = program
        .body
        .iter()
        .filter_map(|statement| match statement {
            Statement::VariableDeclaration(it) if is_private_unique_symbol(it) => Some(it),
            _ => None,
        })
        .flat_map(|it| it.declarations.iter())
        .filter_map(|it| it.id.get_binding_identifier())
        .map(|it| it.name.as_str())
        .collect();
    program
        .body
        .iter()
        .filter_map(type_alias)
        .filter(|alias| {
            alias.type_parameters.is_none() && is_branded(&alias.type_annotation, &symbols)
        })
        .map(|alias| alias.id.name.to_string())
        .collect()
}

fn type_alias<'s, 'a>(statement: &'s Statement<'a>) -> Option<&'s TSTypeAliasDeclaration<'a>> {
    match statement {
        Statement::TSTypeAliasDeclaration(it) => Some(it),
        Statement::ExportDeclaration(export) => match &export.declaration {
            Declaration::TSTypeAliasDeclaration(it) => Some(it),
            _ => None,
        },
        _ => None,
    }
}

fn is_branded(annotation: &TSType, symbols: &HashSet<&str>) -> bool {
    let TSType::TSIntersectionType(intersection) = annotation else {
        return false;
    };
    intersection.types.iter().any(|part| {
        let TSType::TSTypeLiteral(literal) = part else {
            return false;
        };
        literal.members.iter().any(|member| {
            matches!(
                member,
                TSSignature::TSPropertySignature(property)
                    if matches!(&property.key, PropertyKey::Identifier(key) if symbols.contains(key.name.as_str()))
            )
        })
    })
}

pub(super) fn is_brand(annotation: &TSType, brands: &HashSet<String>) -> bool {
    matches!(
        annotation,
        TSType::TSTypeReference(reference)
            if reference.type_arguments.is_none()
                && matches!(&reference.type_name, TSTypeName::IdentifierReference(it) if brands.contains(it.name.as_str()))
    )
}
