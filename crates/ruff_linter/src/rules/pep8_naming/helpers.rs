use itertools::Itertools;

use ruff_python_ast::name::UnqualifiedName;
use ruff_python_ast::{self as ast, Expr, Stmt};
use ruff_python_semantic::{BindingKind, SemanticModel, analyze};
use ruff_python_stdlib::str::{is_cased_lowercase, is_cased_uppercase};

pub(super) fn is_camelcase(name: &str) -> bool {
    !is_cased_lowercase(name) && !is_cased_uppercase(name) && !name.contains('_')
}

/// Returns `true` if a `cdef class` is defined in C rather than in the Cython source.
///
/// That is the case for a class with `extern` visibility and for any class inside a
/// `cdef extern from` block. The visibility on a node only reflects what is written on that
/// declaration, so the enclosing block has to be checked too. `enclosing` is the class's own
/// statement followed by its ancestors, as returned by `SemanticModel::current_statements` or
/// `SemanticModel::statements`.
pub(crate) fn is_extern_c_class<'a>(
    class_def: &ast::StmtCClassDef,
    enclosing: impl IntoIterator<Item = &'a Stmt>,
) -> bool {
    class_def.payload.visibility == ast::CVisibility::Extern || is_in_c_extern_block(enclosing)
}

/// Returns `true` if any of the given statements is a `cdef extern from` block.
pub(crate) fn is_in_c_extern_block<'a>(statements: impl IntoIterator<Item = &'a Stmt>) -> bool {
    statements.into_iter().any(Stmt::is_c_extern_stmt)
}

/// Returns the names of the variables a `cdef` declaration introduces.
///
/// Function declarations are skipped, but function-pointer variables are included. Declarations
/// with `extern` visibility or inside a `cdef extern from` block are skipped because their names
/// are defined in C.
pub(super) fn c_variable_names<'a>(
    semantic: &SemanticModel,
    c_decl: &'a ast::StmtCDecl,
) -> impl Iterator<Item = &'a ast::Identifier> {
    let payload = &*c_decl.payload;
    let is_extern = payload.visibility == ast::CVisibility::Extern
        || is_in_c_extern_block(semantic.current_statements());
    payload
        .declarators
        .iter()
        .filter(|declarator| !declarator.is_function_declaration())
        .filter_map(ast::CDeclarator::name)
        .filter(move |_| !is_extern)
}

/// An abstract prototype parameter can spell a type name without declaring a parameter name.
/// Keep untyped names such as `self`, but do not mistake a known or imported type for an untyped
/// name. Includes and wildcard cimports may supply types without individual bindings.
pub(super) fn c_parameter_name<'a>(
    semantic: &SemanticModel,
    parameter: &'a ast::CParameter,
) -> Option<&'a ast::Identifier> {
    if let Some(name) = parameter.declarator.name() {
        return Some(name);
    }
    let name = parameter.implicit_name()?;
    if semantic.has_builtin_binding(name)
        || semantic.is_cython_companion_name(name)
        || semantic.has_unresolved_cython_companion()
        || semantic.cython_wildcard_imports_may_define_names()
        || semantic.lookup_symbol(name).binding_id().is_some_and(|id| {
            let binding = semantic.binding(id);
            binding.is_cimport()
                || matches!(
                    binding.kind,
                    BindingKind::Builtin
                        | BindingKind::CTypeDefinition
                        | BindingKind::ClassDefinition(_)
                        | BindingKind::CClassDefinition(_)
                )
        })
    {
        return None;
    }
    Some(name)
}

pub(super) fn is_mixed_case(name: &str) -> bool {
    !is_cased_lowercase(name)
        && name
            .strip_prefix('_')
            .unwrap_or(name)
            .chars()
            .next()
            .map_or_else(|| false, char::is_lowercase)
}

pub(super) fn is_acronym(name: &str, asname: &str) -> bool {
    name.chars().filter(|c| c.is_uppercase()).join("") == asname
}

/// Returns `true` if the statement is an assignment to a named tuple.
pub(super) fn is_named_tuple_assignment(stmt: &Stmt, semantic: &SemanticModel) -> bool {
    let Stmt::Assign(ast::StmtAssign { value, .. }) = stmt else {
        return false;
    };
    let Expr::Call(ast::ExprCall { func, .. }) = value.as_ref() else {
        return false;
    };
    semantic
        .resolve_qualified_name(func)
        .is_some_and(|qualified_name| {
            matches!(qualified_name.segments(), ["collections", "namedtuple"])
                || semantic.match_typing_qualified_name(&qualified_name, "NamedTuple")
        })
}

/// Returns `true` if the statement is an assignment to a `TypedDict`.
pub(super) fn is_typed_dict_assignment(stmt: &Stmt, semantic: &SemanticModel) -> bool {
    if !semantic.seen_typing() {
        return false;
    }

    let Stmt::Assign(ast::StmtAssign { value, .. }) = stmt else {
        return false;
    };
    let Expr::Call(ast::ExprCall { func, .. }) = value.as_ref() else {
        return false;
    };
    semantic.match_typing_expr(func, "TypedDict")
}

/// Returns `true` if the statement is an assignment to a `TypeVar` or `NewType`.
pub(super) fn is_type_var_assignment(stmt: &Stmt, semantic: &SemanticModel) -> bool {
    if !semantic.seen_typing() {
        return false;
    }

    let Stmt::Assign(ast::StmtAssign { value, .. }) = stmt else {
        return false;
    };
    let Expr::Call(ast::ExprCall { func, .. }) = value.as_ref() else {
        return false;
    };
    semantic
        .resolve_qualified_name(func)
        .is_some_and(|qualified_name| {
            semantic.match_typing_qualified_name(&qualified_name, "TypeVar")
                || semantic.match_typing_qualified_name(&qualified_name, "NewType")
        })
}

/// Returns `true` if the statement is an assignment to a `TypeAlias`.
pub(super) fn is_type_alias_assignment(stmt: &Stmt, semantic: &SemanticModel) -> bool {
    match stmt {
        Stmt::AnnAssign(ast::StmtAnnAssign { annotation, .. }) => {
            semantic.match_typing_expr(annotation, "TypeAlias")
        }
        Stmt::TypeAlias(_) => true,
        _ => false,
    }
}

/// Returns `true` if the statement is an assignment to a `TypedDict`.
pub(super) fn is_typed_dict_class(class_def: &ast::StmtClassDef, semantic: &SemanticModel) -> bool {
    if !semantic.seen_typing() {
        return false;
    }

    analyze::class::any_qualified_base_class(class_def, semantic, |qualified_name| {
        semantic.match_typing_qualified_name(&qualified_name, "TypedDict")
    })
}

/// Returns `true` if a statement appears to be a dynamic import of a Django model.
///
/// For example, in Django, it's common to use `get_model` to access a model dynamically, as in:
/// ```python
/// def migrate_existing_attachment_data(
///     apps: StateApps, schema_editor: BaseDatabaseSchemaEditor
/// ) -> None:
///     Attachment = apps.get_model("zerver", "Attachment")
/// ```
pub(super) fn is_django_model_import(name: &str, stmt: &Stmt, semantic: &SemanticModel) -> bool {
    fn match_model_import(name: &str, expr: &Expr, semantic: &SemanticModel) -> bool {
        let Expr::Call(ast::ExprCall {
            func, arguments, ..
        }) = expr
        else {
            return false;
        };

        if arguments.is_empty() {
            return false;
        }

        // Match against, e.g., `apps.get_model("zerver", "Attachment")`.
        if let Some(unqualified_name) = UnqualifiedName::from_expr(func.as_ref()) {
            if matches!(unqualified_name.segments(), [.., "get_model"]) {
                if let Some(argument) = arguments
                    .find_argument_value("model_name", arguments.args.len().saturating_sub(1))
                {
                    if let Some(string_literal) = argument.as_string_literal_expr() {
                        if string_literal.value.to_str() == name {
                            return true;
                        }
                    } else {
                        return true;
                    }
                }
            }
        }

        // Match against, e.g., `import_string("zerver.models.Attachment")`.
        if semantic.matches_qualified_name(
            func,
            &["django", "utils", "module_loading", "import_string"],
        ) && let Some(argument) = arguments.find_argument_value("dotted_path", 0)
            && let Some(string_literal) = argument.as_string_literal_expr()
            && let Some((.., model)) = string_literal.value.to_str().rsplit_once('.')
            && model == name
        {
            return true;
        }

        false
    }

    match stmt {
        Stmt::AnnAssign(ast::StmtAnnAssign {
            value: Some(value), ..
        }) => match_model_import(name, value.as_ref(), semantic),
        Stmt::Assign(ast::StmtAssign { value, .. }) => {
            match_model_import(name, value.as_ref(), semantic)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{is_acronym, is_camelcase, is_mixed_case};

    #[test]
    fn test_is_camelcase() {
        assert!(is_camelcase("Camel"));
        assert!(is_camelcase("CamelCase"));
        assert!(!is_camelcase("camel"));
        assert!(!is_camelcase("camel_case"));
        assert!(!is_camelcase("CAMEL"));
        assert!(!is_camelcase("CAMEL_CASE"));
    }

    #[test]
    fn test_is_mixed_case() {
        assert!(is_mixed_case("mixedCase"));
        assert!(is_mixed_case("mixed_Case"));
        assert!(is_mixed_case("_mixed_Case"));
        assert!(!is_mixed_case("mixed_case"));
        assert!(!is_mixed_case("MIXED_CASE"));
        assert!(!is_mixed_case(""));
        assert!(!is_mixed_case("_"));
    }

    #[test]
    fn test_is_acronym() {
        assert!(is_acronym("AB", "AB"));
        assert!(is_acronym("AbcDef", "AD"));
        assert!(!is_acronym("AbcDef", "Ad"));
        assert!(!is_acronym("AbcDef", "AB"));
    }
}
