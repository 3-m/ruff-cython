//! Extract docstrings from an AST.

use ruff_python_ast::{self as ast, Stmt};
use ruff_python_semantic::{Definition, DefinitionId, Definitions, Member, MemberKind};

/// Extract a docstring from a function or class body.
pub(crate) fn docstring_from(suite: &[Stmt]) -> Option<&ast::ExprStringLiteral> {
    let stmt = suite.first()?;
    // Require the docstring to be a standalone expression.
    let Stmt::Expr(ast::StmtExpr {
        value,
        range: _,
        node_index: _,
    }) = stmt
    else {
        return None;
    };
    // Only match strings.
    value.as_string_literal_expr()
}

/// Extract a docstring from a `Definition`.
pub(crate) fn extract_docstring<'a>(
    definition: &'a Definition<'a>,
) -> Option<&'a ast::ExprStringLiteral> {
    match definition {
        Definition::Module(module) => docstring_from(module.python_ast),
        Definition::Member(member) => docstring_from(member.body()),
    }
}

#[derive(Copy, Clone)]
pub(crate) enum ExtractionTarget<'a> {
    Class(&'a ast::StmtClassDef),
    Function(&'a ast::StmtFunctionDef),
    CClass(&'a ast::StmtCClassDef),
    CFunction(&'a ast::StmtCFunctionDef),
}

/// Extract a `Definition` from the AST node defined by a `Stmt`.
pub(crate) fn extract_definition<'a>(
    target: ExtractionTarget<'a>,
    parent: DefinitionId,
    definitions: &Definitions<'a>,
) -> Member<'a> {
    let at_module = definitions[parent].is_module();
    let in_class = matches!(
        &definitions[parent],
        Definition::Member(Member {
            kind: MemberKind::Class(_)
                | MemberKind::NestedClass(_)
                | MemberKind::CClass(_)
                | MemberKind::NestedCClass(_),
            ..
        })
    );
    let kind = match target {
        ExtractionTarget::Function(function) if at_module => MemberKind::Function(function),
        ExtractionTarget::Function(function) if in_class => MemberKind::Method(function),
        ExtractionTarget::Function(function) => MemberKind::NestedFunction(function),
        ExtractionTarget::CFunction(function) if at_module => MemberKind::CFunction(function),
        ExtractionTarget::CFunction(function) if in_class => MemberKind::CMethod(function),
        ExtractionTarget::CFunction(function) => MemberKind::NestedCFunction(function),
        ExtractionTarget::Class(class) if at_module => MemberKind::Class(class),
        ExtractionTarget::Class(class) => MemberKind::NestedClass(class),
        ExtractionTarget::CClass(class) if at_module => MemberKind::CClass(class),
        ExtractionTarget::CClass(class) => MemberKind::NestedCClass(class),
    };
    Member { parent, kind }
}
