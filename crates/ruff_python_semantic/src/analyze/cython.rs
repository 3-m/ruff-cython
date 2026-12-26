//! Helpers for reasoning about Cython C types and the GIL.

use ruff_python_ast::helpers::{map_callable, map_subscript};
use ruff_python_ast::name::QualifiedName;
use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{
    self as ast, CDeclarator, CDeclaratorArray, CDeclaratorFunction, CDeclaratorGrouped,
    CDeclaratorPointer, CDeclaratorQualified, CDeclaratorReference, CType, Expr, Stmt,
};
use ruff_python_stdlib::builtins::is_cython_c_type;
use ruff_text_size::Ranged;
use rustc_hash::FxHashSet;

use crate::{
    Binding, BindingId, BindingKind, NodeId, Scope, ScopeId, ScopeKind, SemanticModel, Symbol,
};

/// Returns the module-level `annotation_typing` directive, if one is present.
///
/// Cython only reads compiler-directive comments from the initial comment block.
pub fn module_annotation_typing(source: &str) -> Option<bool> {
    source
        .lines()
        .take_while(|line| {
            let line = line.trim();
            line.is_empty() || line.starts_with('#')
        })
        .filter_map(parse_annotation_typing_directive)
        .last()
}

/// Returns whether Cython's `annotation_typing` directive is enabled at the current location.
///
/// Cython defaults this directive to `True`, but it can be overridden by a module directive or by
/// a `cython.annotation_typing(...)` decorator or context manager on an enclosing statement.
pub fn annotation_typing_enabled(semantic: &SemanticModel, module_value: Option<bool>) -> bool {
    annotation_typing_enabled_at(semantic, semantic.node_id, module_value)
}

fn annotation_typing_enabled_at(
    semantic: &SemanticModel,
    node_id: Option<NodeId>,
    module_value: Option<bool>,
) -> bool {
    annotation_typing_from_statements(
        semantic,
        node_id
            .into_iter()
            .flat_map(|node_id| semantic.statements(node_id)),
        module_value,
    )
}

fn annotation_typing_from_statements<'a>(
    semantic: &SemanticModel,
    mut statements: impl Iterator<Item = &'a Stmt>,
    module_value: Option<bool>,
) -> bool {
    statements
        .find_map(|statement| {
            let decorators = match statement {
                Stmt::FunctionDef(function) => &function.decorator_list,
                Stmt::ClassDef(class) => &class.decorator_list,
                Stmt::CFunctionDef(function) => &function.payload.decorator_list,
                Stmt::CClassDef(class) => &class.payload.decorator_list,
                Stmt::With(with) => {
                    return parse_annotation_typing_with(semantic, with);
                }
                _ => return None,
            };
            decorators.iter().find_map(|decorator| {
                parse_annotation_typing_decorator(semantic, &decorator.expression)
            })
        })
        .or(module_value)
        .unwrap_or(true)
}

fn parse_annotation_typing_with(semantic: &SemanticModel, with: &ast::StmtWith) -> Option<bool> {
    with.items
        .iter()
        .filter_map(|item| parse_annotation_typing_decorator(semantic, &item.context_expr))
        .next_back()
}

fn parse_annotation_typing_directive(line: &str) -> Option<bool> {
    let directive = line.trim().strip_prefix('#')?.trim_start();
    let directive = directive.strip_prefix("cython")?.trim_start();
    let directive = directive.strip_prefix(':')?.trim_start();
    directive
        .split(',')
        .filter_map(|item| {
            let (name, value) = item.trim().split_once('=')?;
            if name.trim() != "annotation_typing" {
                return None;
            }
            match value.trim() {
                "True" => Some(true),
                "False" => Some(false),
                _ => None,
            }
        })
        .next_back()
}

fn parse_annotation_typing_decorator(semantic: &SemanticModel, expression: &Expr) -> Option<bool> {
    let (callee, arguments) = match expression {
        Expr::Call(call) => (call.func.as_ref(), Some(call.arguments.args.as_slice())),
        _ => (expression, None),
    };
    if !matches!(
        semantic.resolve_qualified_name(callee)?.segments(),
        ["cython", "annotation_typing"]
    ) {
        return None;
    }
    match arguments {
        None | Some([] | [Expr::NoneLiteral(_)]) => Some(true),
        Some([Expr::BooleanLiteral(boolean)]) => Some(boolean.value),
        Some(_) => None,
    }
}

/// Returns `true` if `name` is a builtin type that Cython treats as a Python object type, as in
/// `cdef list x`.
fn is_known_python_builtin_object_type(name: &str) -> bool {
    matches!(
        name,
        "list"
            | "dict"
            | "tuple"
            | "set"
            | "frozenset"
            | "str"
            | "bytes"
            | "unicode"
            | "type"
            | "bytearray"
    )
}

/// Returns the name of a plain, unqualified C type name, such as `list` or `object`.
///
/// Returns `None` for anything that Cython can map to a C type: a signed, unsigned, long, short or
/// complex type, a dotted path, or a pointer or other compound type.
fn plain_c_type_name(c_type: &ast::CType) -> Option<&str> {
    let ast::CType::Name(ast::CTypeName {
        path,
        name: Some(name),
        signedness: ast::CSignedness::Unspecified,
        longness: ast::CLongness::Unspecified,
        is_complex: false,
        is_basic: false,
        ..
    }) = c_type
    else {
        return None;
    };
    path.is_empty().then_some(name.as_str())
}

/// Returns `true` if the C type is spelled `object`.
pub fn is_object_c_type(c_type: &ast::CType) -> bool {
    plain_c_type_name(c_type) == Some("object")
}

/// Returns `true` if values of the C type are Python objects, such as `object`, a builtin type like
/// `list`, or a Python or extension class defined in the current file.
///
/// Any other type, such as `double` or `unsigned char`, holds a C value, and assigning to a
/// variable of that type converts the assigned value.
pub fn is_python_object_c_type(semantic: &SemanticModel, c_type: &ast::CType) -> bool {
    is_python_object_c_type_inner(semantic, c_type, &mut FxHashSet::default())
}

fn is_python_object_c_type_inner(
    semantic: &SemanticModel,
    c_type: &ast::CType,
    visited: &mut FxHashSet<crate::BindingId>,
) -> bool {
    let Some(name) = plain_c_type_name(c_type) else {
        return false;
    };

    if name == "object" || is_known_python_builtin_object_type(name) {
        return true;
    }

    semantic
        .lookup_symbol(name)
        .binding_id()
        .is_some_and(|binding_id| {
            if !visited.insert(binding_id) {
                return false;
            }
            match semantic.binding(binding_id).kind {
                BindingKind::ClassDefinition(_) | BindingKind::CClassDefinition(_) => true,
                BindingKind::CTypeDefinition => semantic
                    .binding(binding_id)
                    .statement(semantic)
                    .and_then(|statement| statement.as_c_typedef_stmt())
                    .is_some_and(|typedef| {
                        is_python_object_c_type_inner(semantic, &typedef.base_type, visited)
                    }),
                _ => false,
            }
        })
}

/// Returns `true` if the parameter of a `cdef` or `cpdef` function holds a Python object. An
/// untyped parameter is a Python object.
///
/// A parameter such as `t: cython.double` has an implicit name and a Python-style annotation that
/// names a C type, so it is classified by its annotation.
pub fn is_python_object_c_parameter(semantic: &SemanticModel, parameter: &ast::CParameter) -> bool {
    if parameter.implicit_name().is_some() {
        return parameter
            .annotation
            .as_deref()
            .is_none_or(|annotation| is_python_object_annotation(semantic, annotation));
    }

    parameter
        .base_type
        .as_deref()
        .is_none_or(|c_type| is_python_object_c_type(semantic, c_type))
}

/// Returns `true` only when a Python-style annotation positively identifies a C value type.
///
/// Unlike `is_python_object_annotation`, unresolved annotations are not treated as C types.
/// This distinction matters for ordinary Python annotations and for names that are unresolved
/// because a Python value shadows a Cython module alias.
pub fn is_c_type_annotation(semantic: &SemanticModel, annotation: &Expr) -> bool {
    is_c_type_annotation_at(semantic, annotation, semantic.node_id)
}

fn is_c_type_annotation_at(
    semantic: &SemanticModel,
    annotation: &Expr,
    node_id: Option<NodeId>,
) -> bool {
    if !semantic.source_type.is_cython()
        || !annotation_typing_enabled_at(semantic, node_id, semantic.cython_annotation_typing())
    {
        return false;
    }
    is_c_type_annotation_expr(semantic, annotation)
}

fn is_c_type_annotation_expr(semantic: &SemanticModel, annotation: &Expr) -> bool {
    if matches!(
        annotation,
        Expr::BinOp(ast::ExprBinOp {
            op: ast::Operator::BitOr,
            ..
        })
    ) {
        return false;
    }
    if let Expr::Subscript(ast::ExprSubscript { value, .. }) = annotation
        && (semantic.match_typing_expr(value, "Optional")
            || semantic.match_typing_expr(value, "Union"))
    {
        return false;
    }

    let annotation = map_subscript(annotation);
    if let Some(qualified_name) = semantic.resolve_qualified_name(annotation) {
        return match qualified_name.segments() {
            ["cython", name] => {
                *name != "object"
                    && !is_known_python_builtin_object_type(name)
                    && (is_cython_c_type(name)
                        || matches!(
                            *name,
                            "pymutex" | "pythread_type_lock" | "pycritical_section"
                        ))
            }
            ["", "float" | "complex" | "bool"] => true,
            _ => false,
        };
    }

    let Some(name) = annotation.as_name_expr() else {
        return false;
    };
    semantic
        .lookup_symbol(&name.id)
        .binding_id()
        .is_some_and(|binding_id| {
            matches!(
                semantic.binding(binding_id).kind,
                BindingKind::CTypeDefinition
            )
        })
}

/// Returns `true` if a Cython type expression denotes a Python object type.
///
/// Cython uses the same type expressions for Python-style annotations and declarations such as
/// `cython.locals` and `cython.declare`.
///
/// - A union, such as `list | None` or `Optional[list]`, is always a Python object.
/// - An expression that resolves to `cython.<name>` is a C type unless `<name>` is `object` or a
///   builtin object type.
/// - The bare builtins `float`, `complex` and `bool` are the C types `double`, `double complex`
///   and `bint`. Other builtins, such as `int` and `list`, and classes are Python objects.
/// - A name bound by a `cdef class` in this file is a Python object.
/// - Anything else is conservatively treated as a C type: a name that is bound by a `cimport` or
///   by a C declaration such as `ctypedef`, `struct` or `enum`, or that can't be resolved.
pub fn is_python_object_cython_type_expr(semantic: &SemanticModel, expression: &Expr) -> bool {
    match expression {
        Expr::BinOp(ast::ExprBinOp {
            op: ast::Operator::BitOr,
            ..
        }) => return true,
        Expr::Subscript(ast::ExprSubscript { value, .. })
            if semantic.match_typing_expr(value, "Optional")
                || semantic.match_typing_expr(value, "Union") =>
        {
            return true;
        }

        _ => {}
    }

    let expression = map_subscript(expression);

    let Some(qualified_name) = semantic.resolve_qualified_name(expression) else {
        // `resolve_qualified_name` doesn't resolve extension types, but they are Python objects.
        return expression.as_name_expr().is_some_and(|name| {
            semantic
                .lookup_symbol(&name.id)
                .binding_id()
                .is_some_and(|binding_id| {
                    matches!(
                        semantic.binding(binding_id).kind,
                        BindingKind::CClassDefinition(_)
                    )
                })
        });
    };

    match qualified_name.segments() {
        ["cython", name] => *name == "object" || is_known_python_builtin_object_type(name),
        ["", "float" | "complex" | "bool"] => false,
        _ => !is_cimported_expr(semantic, expression),
    }
}

/// Returns `true` if a Python-style annotation on a C parameter denotes a Python object.
fn is_python_object_annotation(semantic: &SemanticModel, annotation: &Expr) -> bool {
    !semantic.cython_annotation_typing_enabled()
        || is_python_object_cython_type_expr(semantic, annotation)
}

/// Returns `true` if the expression names a Cython fused type.
pub fn is_fused_type(semantic: &SemanticModel, expr: &Expr) -> bool {
    if !semantic.source_type.is_cython() {
        return false;
    }
    let Expr::Name(name) = expr else {
        return false;
    };
    let Some(binding_id) = semantic.resolve_name(name) else {
        return semantic
            .global_scope()
            .get_all(&name.id)
            .any(|binding_id| binding_is_fused(semantic.binding(binding_id), semantic));
    };
    let binding = semantic.binding(binding_id);
    match binding.kind {
        BindingKind::CTypeDefinition => binding_is_fused(binding, semantic),
        BindingKind::Assignment => binding.statement(semantic).is_some_and(|stmt| {
            let Stmt::Assign(ast::StmtAssign { value, .. }) = stmt else {
                return false;
            };
            let Expr::Call(ast::ExprCall { func, .. }) = value.as_ref() else {
                return false;
            };
            semantic
                .resolve_qualified_name(func)
                .is_some_and(|name| matches!(name.segments(), ["cython", "fused_type"]))
        }),
        _ => false,
    }
}

fn binding_is_fused(binding: &crate::Binding, semantic: &SemanticModel) -> bool {
    binding
        .statement(semantic)
        .is_some_and(|stmt| matches!(stmt, Stmt::CFused(_)))
}

/// Returns `true` if the leftmost name of the expression is bound by a `cimport`.
/// Returns `true` if the expression resolves through a Cython `cimport`.
///
/// This is deliberately broader than fused-type detection: Cython declarations imported from a
/// `.pxd` do not carry enough type information here to distinguish fused types from other C
/// entities. Callers use this as a conservative guard against rewrites that are invalid for C
/// values, while ordinary Python imports remain unaffected.
pub fn is_cimported_expr(semantic: &SemanticModel, expr: &Expr) -> bool {
    if !semantic.source_type.is_cython() {
        return false;
    }
    let mut expr = expr;
    while let Expr::Attribute(ast::ExprAttribute { value, .. }) = expr {
        expr = value;
    }
    let Expr::Name(ast::ExprName { id, .. }) = expr else {
        return false;
    };
    semantic
        .lookup_symbol(id)
        .binding_id()
        .is_some_and(|binding_id| semantic.binding(binding_id).is_cimport())
}

/// Returns `true` if the outermost function declarator is marked `nogil`.
///
/// Like [`CDeclarator::parameters`], this descends through wrappers such as the pointer in
/// `cdef int *f(int a) nogil`.
fn is_nogil_declarator(declarator: &CDeclarator) -> bool {
    match declarator {
        CDeclarator::Function(CDeclaratorFunction { nogil, .. }) => *nogil,
        CDeclarator::Name(_) | CDeclarator::Operator(_) => false,
        CDeclarator::Pointer(CDeclaratorPointer { base, .. })
        | CDeclarator::Qualified(CDeclaratorQualified { base, .. })
        | CDeclarator::Reference(CDeclaratorReference { base, .. })
        | CDeclarator::Array(CDeclaratorArray { base, .. }) => is_nogil_declarator(base),
        CDeclarator::Grouped(CDeclaratorGrouped { inner, .. }) => is_nogil_declarator(inner),
    }
}

/// Returns `true` if the expression is a call to `cython.parallel.prange`.
pub fn is_prange_call(expr: &Expr, semantic: &SemanticModel) -> bool {
    if !semantic.source_type.is_cython() {
        return false;
    }
    let Expr::Call(ast::ExprCall { func, .. }) = expr else {
        return false;
    };
    semantic
        .resolve_qualified_name(func)
        .is_some_and(|qualified_name| {
            matches!(qualified_name.segments(), ["cython", "parallel", "prange"])
        })
}

/// Returns `true` if the current statement is inside the body of a `prange` loop.
///
/// Cython treats a variable updated with an in-place operator anywhere in a `prange` body as a
/// reduction shared across threads, while a plain assignment keeps the variable private to each
/// thread. So `total = total + x` and `total += x` mean different things there:
///
/// ```cython
/// for i in prange(n, nogil=True):
///     total = total + x  # private to each thread
///     total += x         # summed across threads
/// ```
pub fn in_prange_body(semantic: &SemanticModel) -> bool {
    if !semantic.source_type.is_cython() {
        return false;
    }
    let Some(current) = semantic.current_statements().next() else {
        return false;
    };
    semantic.current_statements().skip(1).any(|stmt| {
        if let Stmt::For(ast::StmtFor { iter, body, .. }) = stmt {
            is_prange_call(iter, semantic)
                && body
                    .iter()
                    .any(|child| child.range().contains_range(current.range()))
        } else {
            false
        }
    })
}

/// Returns whether the current function may be compiled as `cpdef`.
///
/// Pure Python mode uses `@cython.ccall` or an augmenting declaration. Companions only expose
/// names here, so a function or class they declare may have a `cpdef` signature.
pub fn may_be_cpdef_function(semantic: &SemanticModel) -> bool {
    if !semantic.source_type.is_cython() {
        return false;
    }
    // Comprehension scopes do not change which function owns a new closure.
    let Some(scope) = semantic
        .current_scopes()
        .find(|scope| !matches!(scope.kind, ScopeKind::Generator { .. }))
    else {
        return false;
    };
    let function = match scope.kind {
        ScopeKind::CFunction(function) => {
            return function.payload.kind == ast::CDefKind::Cpdef;
        }
        ScopeKind::Function(function) => function,
        _ => return false,
    };

    for decorator in &function.decorator_list {
        match semantic
            .resolve_qualified_name(map_callable(&decorator.expression))
            .as_ref()
            .map(QualifiedName::segments)
        {
            Some(["cython", "ccall"]) => return true,
            Some(["cython", "cfunc"]) => return false,
            _ => {}
        }
    }
    if semantic.cython_declarations_may_be_incomplete() {
        return true;
    }

    match semantic
        .first_non_type_parent_scope(scope)
        .map(|parent| parent.kind)
    {
        Some(ScopeKind::Module) => semantic.is_cython_companion_name(function.name.as_str()),
        Some(ScopeKind::Class(class)) => semantic.is_cython_companion_name(class.name.as_str()),
        Some(ScopeKind::CClass(class)) => semantic.is_cython_companion_name(
            class
                .payload
                .as_name
                .as_ref()
                .unwrap_or(&class.payload.name)
                .as_str(),
        ),
        _ => false,
    }
}

/// Returns `true` if the current statement may run without the GIL: it is in a `nogil` function,
/// in a function defined inside a `cdef nogil:` block, or in a `with nogil:` block.
///
/// Cython rejects Python object operations, including creating a closure such as a generator
/// expression, in such code.
pub fn in_nogil_context(semantic: &SemanticModel) -> bool {
    if !semantic.source_type.is_cython() {
        return false;
    }
    if matches!(
        semantic.current_scope().kind,
        ScopeKind::CFunction(function) if is_nogil_declarator(&function.payload.declarator)
    ) {
        return true;
    }

    semantic.current_statements().any(|stmt| match stmt {
        Stmt::CDefBlock(block) => block.nogil,
        Stmt::With(with) => with.items.iter().any(|item| {
            matches!(
                &item.context_expr,
                ast::Expr::CGil(ast::ExprCGil {
                    state: ast::CGilState::NoGil,
                    ..
                })
            )
        }),
        _ => false,
    })
}

pub fn binding_has_declared_c_type(binding: &Binding, semantic: &SemanticModel) -> bool {
    if !semantic.source_type.is_cython() {
        return false;
    }
    let declaration_node_id = binding.source.or(semantic.node_id);
    match binding.kind {
        BindingKind::CDeclaration => {
            let declaration = match binding.statement(semantic) {
                Some(Stmt::CDecl(declaration)) => declaration,
                // `cython.declare(value=object)` declares a Python object, while any other
                // keyword value, such as `cython.int`, declares a C type.
                Some(Stmt::Expr(ast::StmtExpr { value, .. })) => {
                    return !declare_keyword_is_object(value, binding, semantic);
                }
                Some(Stmt::AnnAssign(ast::StmtAnnAssign { annotation, .. })) => {
                    return is_c_type_annotation_at(semantic, annotation, declaration_node_id);
                }

                _ => return true,
            };
            declaration
                .payload
                .declarators
                .iter()
                .find(|declarator| {
                    declarator
                        .name()
                        .is_some_and(|name| name.range() == binding.range())
                })
                .is_none_or(|declarator| {
                    !is_python_object_declaration(
                        semantic,
                        declaration.payload.base_type.as_deref(),
                        Some(declarator),
                    )
                })
        }
        BindingKind::Argument => match binding.statement(semantic) {
            Some(Stmt::FunctionDef(function)) => function
                .parameters
                .iter()
                .find(|parameter| parameter.name.range() == binding.range())
                .is_some_and(|parameter| {
                    parameter.annotation().is_some_and(|annotation| {
                        is_c_type_annotation_at(semantic, annotation, declaration_node_id)
                    }) || parameter.cython.as_deref().is_some_and(|cython| {
                        !is_python_object_declaration(
                            semantic,
                            cython.base_type.as_deref(),
                            cython.declarator.as_deref(),
                        )
                    })
                }),
            Some(Stmt::CFunctionDef(function)) => function
                .payload
                .declarator
                .parameters()
                .and_then(|parameters| {
                    parameters.iter().find(|parameter| {
                        parameter
                            .name()
                            .is_some_and(|name| name.range() == binding.range())
                    })
                })
                .is_some_and(|parameter| {
                    parameter.annotation.as_deref().is_some_and(|annotation| {
                        is_c_type_annotation_at(semantic, annotation, declaration_node_id)
                    }) || (parameter.implicit_name().is_none()
                        && !is_python_object_declaration(
                            semantic,
                            parameter.base_type.as_deref(),
                            Some(&parameter.declarator),
                        ))
                }),
            _ => false,
        },
        BindingKind::Annotation | BindingKind::Assignment => match binding.statement(semantic) {
            Some(Stmt::AnnAssign(ast::StmtAnnAssign { annotation, .. })) => {
                is_c_type_annotation_at(semantic, annotation, declaration_node_id)
            }
            _ => false,
        },
        _ => false,
    }
}

pub fn binding_is_bint(binding: &Binding, semantic: &SemanticModel) -> bool {
    if !semantic.source_type.is_cython() {
        return false;
    }
    let declaration_node_id = binding.source.or(semantic.node_id);
    match binding.kind {
        BindingKind::CDeclaration => match binding.statement(semantic) {
            Some(Stmt::CDecl(declaration)) => declaration
                .payload
                .declarators
                .iter()
                .find(|declarator| {
                    declarator
                        .name()
                        .is_some_and(|name| name.range() == binding.range())
                })
                .is_some_and(|declarator| {
                    matches!(declarator, CDeclarator::Name(_))
                        && declaration
                            .payload
                            .base_type
                            .as_ref()
                            .is_some_and(|c_type| is_bint_c_type(c_type, semantic))
                }),
            Some(Stmt::Expr(ast::StmtExpr { value, .. })) => {
                declare_keyword_is_bint(value, binding, semantic)
            }
            Some(Stmt::AnnAssign(ast::StmtAnnAssign { annotation, .. })) => {
                is_bint_annotation_at(semantic, annotation, declaration_node_id)
            }
            _ => false,
        },
        BindingKind::Argument => match binding.statement(semantic) {
            Some(Stmt::FunctionDef(function)) => function
                .parameters
                .iter()
                .find(|parameter| parameter.name.range() == binding.range())
                .is_some_and(|parameter| {
                    parameter.annotation().is_some_and(|annotation| {
                        is_bint_annotation_at(semantic, annotation, declaration_node_id)
                    }) || parameter.cython.as_deref().is_some_and(|cython| {
                        cython
                            .base_type
                            .as_ref()
                            .is_some_and(|c_type| is_bint_c_type(c_type, semantic))
                    })
                }),
            Some(Stmt::CFunctionDef(function)) => function
                .payload
                .declarator
                .parameters()
                .and_then(|parameters| {
                    parameters.iter().find(|parameter| {
                        parameter
                            .name()
                            .is_some_and(|name| name.range() == binding.range())
                    })
                })
                .is_some_and(|parameter| {
                    parameter.annotation.as_deref().is_some_and(|annotation| {
                        is_bint_annotation_at(semantic, annotation, declaration_node_id)
                    }) || parameter
                        .base_type
                        .as_ref()
                        .is_some_and(|c_type| is_bint_c_type(c_type, semantic))
                }),
            _ => false,
        },
        BindingKind::Annotation | BindingKind::Assignment => match binding.statement(semantic) {
            Some(Stmt::AnnAssign(ast::StmtAnnAssign { annotation, .. })) => {
                is_bint_annotation_at(semantic, annotation, declaration_node_id)
            }
            _ => false,
        },
        _ => false,
    }
}

pub fn is_bint_c_type(c_type: &CType, semantic: &SemanticModel) -> bool {
    if !semantic.source_type.is_cython() {
        return false;
    }
    is_bint_c_type_inner(c_type, semantic, &mut FxHashSet::default())
}

fn is_bint_c_type_inner(
    c_type: &CType,
    semantic: &SemanticModel,
    visited: &mut FxHashSet<BindingId>,
) -> bool {
    if let CType::Qualified(qualified) = c_type {
        return is_bint_c_type_inner(&qualified.base_type, semantic, visited);
    }

    let CType::Name(ast::CTypeName {
        path,
        name: Some(name),
        ..
    }) = c_type
    else {
        return false;
    };
    if !path.is_empty() {
        return false;
    }
    if name == "bint" {
        return true;
    }

    let Some(binding_id) = semantic.lookup_symbol(name).binding_id() else {
        return false;
    };
    if !visited.insert(binding_id) {
        return false;
    }
    semantic
        .binding(binding_id)
        .statement(semantic)
        .is_some_and(|statement| {
            matches!(
                statement,
                Stmt::CTypedef(typedef)
                    if is_bint_c_type_inner(&typedef.base_type, semantic, visited)
            )
        })
}

fn is_bint_annotation_at(
    semantic: &SemanticModel,
    annotation: &Expr,
    node_id: Option<NodeId>,
) -> bool {
    annotation_typing_enabled_at(semantic, node_id, semantic.cython_annotation_typing())
        && is_bint_cython_type_expr(semantic, annotation)
}

fn is_bint_cython_type_expr(semantic: &SemanticModel, expression: &Expr) -> bool {
    if semantic
        .resolve_qualified_name(expression)
        .is_some_and(|name| matches!(name.segments(), ["cython", "bint"] | ["", "bool"]))
    {
        return true;
    }
    let Some(name) = expression.as_name_expr() else {
        return false;
    };
    semantic
        .lookup_symbol(&name.id)
        .binding_id()
        .and_then(|binding_id| semantic.binding(binding_id).statement(semantic))
        .is_some_and(|statement| {
            matches!(
                statement,
                Stmt::CTypedef(typedef) if is_bint_c_type(&typedef.base_type, semantic)
            )
        })
}

pub fn name_has_declared_c_type(semantic: &SemanticModel, name: &str) -> bool {
    if !semantic.source_type.is_cython() {
        return false;
    }
    scope_has_declared_c_type(semantic, semantic.scope_id, semantic.current_scope(), name)
}

pub fn scope_has_declared_c_type(
    semantic: &SemanticModel,
    scope_id: ScopeId,
    scope: &Scope,
    name: &str,
) -> bool {
    if !semantic.source_type.is_cython() {
        return false;
    }
    let symbol = semantic.lookup_symbol_in_scope(name, scope_id, false);
    let has_c_typed_binding = scope
        .get_all(name)
        .chain(symbol.binding_id())
        .any(|binding_id| binding_has_declared_c_type(semantic.binding(binding_id), semantic));
    // Cython comprehension targets can bind to the enclosing function's `global` C variable.
    let has_enclosing_global_binding = semantic
        .scopes
        .ancestor_ids(scope_id)
        .find(|&ancestor_id| semantic.scopes[ancestor_id].kind.is_function_body())
        .is_some_and(|function_scope_id| {
            semantic.scopes[function_scope_id]
                .get_all(name)
                .any(|binding_id| semantic.binding(binding_id).is_global())
        });
    // Companion declarations provide names but not declaration kinds, so treat them as
    // potentially C-typed unless a local Python binding shadows the name.
    let has_global_companion_binding = semantic.is_cython_companion_name(name)
        && (symbol.binding_id().is_some_and(|binding_id| {
            let binding = semantic.binding(binding_id);
            binding.is_global()
                || (binding.scope == ScopeId::global()
                    && (scope_id == ScopeId::global()
                        || scope
                            .get_all(name)
                            .all(|binding_id| semantic.binding(binding_id).is_global())))
        }) || scope
            .get_all(name)
            .any(|binding_id| semantic.binding(binding_id).is_global())
            || has_enclosing_global_binding);

    has_c_typed_binding
        || (matches!(symbol, Symbol::External) && semantic.is_cython_companion_name(name))
        || has_global_companion_binding
        || enclosing_function_declares_c_type(semantic, scope_id, name)
}

pub fn name_has_declared_bint_type(semantic: &SemanticModel, name: &str) -> bool {
    if !semantic.source_type.is_cython() {
        return false;
    }
    let symbol = semantic.lookup_symbol(name);
    semantic
        .current_scope()
        .get_all(name)
        .chain(symbol.binding_id())
        .any(|binding_id| binding_is_bint(semantic.binding(binding_id), semantic))
        || enclosing_function_declares_bint_type(semantic, semantic.scope_id, name)
}

#[derive(Clone, Copy)]
enum DeclarationQuery {
    AnyCType,
    Bint,
}

fn enclosing_function_declares_c_type(
    semantic: &SemanticModel,
    scope_id: ScopeId,
    name: &str,
) -> bool {
    enclosing_function_declares_type(semantic, scope_id, name, DeclarationQuery::AnyCType)
}

fn enclosing_function_declares_bint_type(
    semantic: &SemanticModel,
    scope_id: ScopeId,
    name: &str,
) -> bool {
    enclosing_function_declares_type(semantic, scope_id, name, DeclarationQuery::Bint)
}

fn enclosing_function_declares_type(
    semantic: &SemanticModel,
    scope_id: ScopeId,
    name: &str,
    query: DeclarationQuery,
) -> bool {
    let Some(func_scope_id) = semantic
        .scopes
        .ancestor_ids(scope_id)
        .find(|&id| semantic.scopes[id].kind.is_function_body())
    else {
        return false;
    };
    let func_scope = &semantic.scopes[func_scope_id];
    if func_scope_id != scope_id
        && func_scope.get_all(name).any(|binding_id| {
            let binding = semantic.binding(binding_id);
            match query {
                DeclarationQuery::AnyCType => binding_has_declared_c_type(binding, semantic),
                DeclarationQuery::Bint => binding_is_bint(binding, semantic),
            }
        })
    {
        return true;
    }
    let (func_range, body, decorators) = match func_scope.kind {
        ScopeKind::Function(function) => (
            function.range(),
            function.body.as_slice(),
            function.decorator_list.as_slice(),
        ),
        ScopeKind::CFunction(function) => (
            function.range(),
            function.body.as_slice(),
            function.payload.decorator_list.as_slice(),
        ),
        _ => return false,
    };
    if decorators.iter().any(|decorator| match query {
        DeclarationQuery::AnyCType => {
            locals_decorator_declares_c_type(&decorator.expression, name, semantic)
        }
        DeclarationQuery::Bint => {
            locals_decorator_declares_bint_type(&decorator.expression, name, semantic)
        }
    }) {
        return true;
    }
    if semantic.node_id.is_none() {
        return false;
    }

    let current_stmt = semantic.current_statement();
    let mut visitor = CythonDeclarationVisitor {
        semantic,
        name,
        query,
        annotation_typing: annotation_typing_from_statements(
            semantic,
            semantic
                .current_statements()
                .skip_while(|statement| statement.range() != func_range),
            semantic.cython_annotation_typing(),
        ),
        found: false,
    };
    for statement in body {
        if statement.end() <= current_stmt.start() {
            continue;
        }
        visitor.visit_stmt(statement);
        if visitor.found {
            return true;
        }
    }
    false
}

fn locals_decorator_declares_c_type(
    expression: &Expr,
    name: &str,
    semantic: &SemanticModel,
) -> bool {
    cython_locals_type_expr(expression, name, semantic)
        .is_some_and(|type_expr| !is_python_object_cython_type_expr(semantic, type_expr))
}

fn locals_decorator_declares_bint_type(
    expression: &Expr,
    name: &str,
    semantic: &SemanticModel,
) -> bool {
    cython_locals_type_expr(expression, name, semantic)
        .is_some_and(|type_expr| is_bint_cython_type_expr(semantic, type_expr))
}

fn cython_locals_type_expr<'a>(
    expression: &'a Expr,
    name: &str,
    semantic: &SemanticModel,
) -> Option<&'a Expr> {
    let Expr::Call(ast::ExprCall {
        func, arguments, ..
    }) = expression
    else {
        return None;
    };
    if !semantic
        .resolve_qualified_name(func)
        .is_some_and(|qualified_name| matches!(qualified_name.segments(), ["cython", "locals"]))
    {
        return None;
    }

    arguments
        .keywords
        .iter()
        .find(|keyword| keyword.arg.as_deref() == Some(name))
        .map(|keyword| &keyword.value)
}

struct CythonDeclarationVisitor<'ast, 'model> {
    semantic: &'model SemanticModel<'ast>,
    name: &'model str,
    query: DeclarationQuery,
    annotation_typing: bool,
    found: bool,
}

impl<'ast> Visitor<'ast> for CythonDeclarationVisitor<'ast, '_> {
    fn visit_stmt(&mut self, statement: &'ast Stmt) {
        match statement {
            Stmt::FunctionDef(_) | Stmt::CFunctionDef(_) | Stmt::ClassDef(_) => {}
            Stmt::With(with_stmt) => {
                let prev = self.annotation_typing;
                if let Some(enabled) = parse_annotation_typing_with(self.semantic, with_stmt) {
                    self.annotation_typing = enabled;
                }
                visitor::walk_stmt(self, statement);
                self.annotation_typing = prev;
            }
            Stmt::CDecl(declaration) => {
                self.found |=
                    declaration.payload.declarators.iter().any(|declarator| {
                        declarator
                            .name()
                            .is_some_and(|declarator_name| declarator_name.id == self.name)
                            && match self.query {
                                DeclarationQuery::AnyCType => !is_python_object_declaration(
                                    self.semantic,
                                    declaration.payload.base_type.as_deref(),
                                    Some(declarator),
                                ),
                                DeclarationQuery::Bint => {
                                    matches!(declarator, CDeclarator::Name(_))
                                        && declaration.payload.base_type.as_ref().is_some_and(
                                            |c_type| is_bint_c_type(c_type, self.semantic),
                                        )
                                }
                            }
                    });
            }
            Stmt::AnnAssign(annotation) => {
                if self.annotation_typing {
                    self.found |= annotation.target.as_name_expr().is_some_and(|target| {
                        target.id == self.name
                            && match self.query {
                                DeclarationQuery::AnyCType => {
                                    is_c_type_annotation_expr(self.semantic, &annotation.annotation)
                                }
                                DeclarationQuery::Bint => {
                                    is_bint_cython_type_expr(self.semantic, &annotation.annotation)
                                }
                            }
                    });
                }
            }
            Stmt::Expr(ast::StmtExpr { value, .. }) => {
                self.found |= match self.query {
                    DeclarationQuery::AnyCType => {
                        declare_expr_has_c_type(value, self.name, self.semantic)
                    }
                    DeclarationQuery::Bint => {
                        declare_expr_has_bint_type(value, self.name, self.semantic)
                    }
                };
            }
            _ => visitor::walk_stmt(self, statement),
        }
    }
}

fn declare_expr_has_c_type(expr: &Expr, name: &str, semantic: &SemanticModel) -> bool {
    let Expr::Call(ast::ExprCall {
        func, arguments, ..
    }) = expr
    else {
        return false;
    };
    if !semantic
        .resolve_qualified_name(func)
        .is_some_and(|qualified_name| matches!(qualified_name.segments(), ["cython", "declare"]))
    {
        return false;
    }
    arguments.keywords.iter().any(|keyword| {
        keyword.arg.as_deref() == Some(name)
            && !is_python_object_cython_type_expr(semantic, &keyword.value)
    })
}

fn declare_expr_has_bint_type(expr: &Expr, name: &str, semantic: &SemanticModel) -> bool {
    let Expr::Call(ast::ExprCall {
        func, arguments, ..
    }) = expr
    else {
        return false;
    };
    if !semantic
        .resolve_qualified_name(func)
        .is_some_and(|qualified_name| matches!(qualified_name.segments(), ["cython", "declare"]))
    {
        return false;
    }
    arguments.keywords.iter().any(|keyword| {
        keyword.arg.as_deref() == Some(name) && is_bint_cython_type_expr(semantic, &keyword.value)
    })
}

fn declare_keyword_is_object(call: &Expr, binding: &Binding, semantic: &SemanticModel) -> bool {
    let Expr::Call(ast::ExprCall { arguments, .. }) = call else {
        return false;
    };
    arguments
        .keywords
        .iter()
        .find(|keyword| {
            keyword
                .arg
                .as_ref()
                .is_some_and(|name| name.range() == binding.range())
        })
        .is_some_and(|keyword| is_python_object_cython_type_expr(semantic, &keyword.value))
}

fn declare_keyword_is_bint(call: &Expr, binding: &Binding, semantic: &SemanticModel) -> bool {
    let Expr::Call(ast::ExprCall { arguments, .. }) = call else {
        return false;
    };
    arguments
        .keywords
        .iter()
        .find(|keyword| {
            keyword
                .arg
                .as_ref()
                .is_some_and(|name| name.range() == binding.range())
        })
        .is_some_and(|keyword| is_bint_cython_type_expr(semantic, &keyword.value))
}

fn is_python_object_declaration(
    semantic: &SemanticModel,
    base_type: Option<&CType>,
    declarator: Option<&CDeclarator>,
) -> bool {
    base_type.is_some_and(|c_type| is_python_object_c_type(semantic, c_type))
        && declarator.is_none_or(|declarator| matches!(declarator, CDeclarator::Name(_)))
}

#[cfg(test)]
mod tests {
    use super::module_annotation_typing;

    #[test]
    fn directive_header_respects_shebang_and_last_override() {
        assert_eq!(
            module_annotation_typing(
                "#!/usr/bin/env python3\n# cython: annotation_typing=False\n# cython: annotation_typing=True\nimport cython\n"
            ),
            Some(true)
        );
        assert_eq!(
            module_annotation_typing(
                "#!/usr/bin/env python3\n# cython: annotation_typing=True\n# cython: language_level=3\n# cython: annotation_typing=False\n"
            ),
            Some(false)
        );
    }
}
