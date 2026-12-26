use ruff_python_ast::{self as ast, ElifElseClause, Expr, Identifier, Stmt};
use rustc_hash::FxHashSet;

use ruff_python_ast::visitor;
use ruff_python_ast::visitor::Visitor;
use ruff_python_semantic::SemanticModel;
use ruff_python_semantic::analyze::cython::is_object_c_type;
use ruff_text_size::{Ranged, TextRange};

/// An assignment or C declaration immediately followed by a return of a name.
pub(super) struct AssignmentReturn<'a> {
    pub(super) assignment: &'a Stmt,
    pub(super) returned: &'a ast::ExprName,
    pub(super) return_stmt: &'a Stmt,
    pub(super) enclosing_finally: Vec<TextRange>,
}

#[derive(Default)]
pub(super) struct Stack<'data> {
    /// The `return` statements in the current function.
    pub(super) returns: Vec<&'data ast::StmtReturn>,
    /// The `elif` or `else` statements in the current function.
    pub(super) elifs_elses: Vec<(&'data [Stmt], &'data ElifElseClause)>,
    /// The non-local variables in the current function.
    pub(super) non_locals: FxHashSet<&'data str>,
    /// The annotated variables in the current function.
    ///
    /// For example, consider:
    /// ```python
    /// x: int
    ///
    /// if True:
    ///    x = foo()
    ///    return x
    /// ```
    ///
    /// In this case, the annotation on `x` is used to cast the return value
    /// of `foo()` to an `int`. Removing the `x = foo()` statement would
    /// change the return type of the function.
    pub(super) annotations: FxHashSet<&'data str>,
    /// Whether the current function is a generator.
    pub(super) is_generator: bool,
    pub(super) assignment_returns: Vec<AssignmentReturn<'data>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ReturnAnalysis {
    FunctionBody,
    UnnecessaryAssign,
}

pub(super) struct ReturnVisitor<'semantic, 'data> {
    analysis: ReturnAnalysis,
    /// The semantic model of the current file.
    semantic: &'semantic SemanticModel<'data>,
    /// Whether the file is a Cython source file, where an annotation also sets a C type.
    is_cython: bool,
    /// The current stack of nodes.
    pub(super) stack: Stack<'data>,
    /// The preceding sibling of the current node.
    sibling: Option<&'data Stmt>,
    /// Enclosing `finally` suites that can observe a returned binding.
    finally_suites: Vec<TextRange>,
}

impl<'semantic, 'data> ReturnVisitor<'semantic, 'data> {
    pub(super) fn new(
        semantic: &'semantic SemanticModel<'data>,
        is_cython: bool,
        analysis: ReturnAnalysis,
    ) -> Self {
        Self {
            analysis,
            semantic,
            is_cython,
            stack: Stack::default(),
            sibling: None,
            finally_suites: Vec::new(),
        }
    }

    fn preceding_assignment(&self) -> Option<&'data Stmt> {
        match self.sibling? {
            stmt @ (Stmt::Assign(_) | Stmt::CDecl(_)) => Some(stmt),
            // `with open(...) as f: x = f.read()` can be followed by `return x`.
            Stmt::With(with)
                if let Some(last @ Stmt::Assign(_)) = with.body.last()
                    && !has_conditional_body(with, self.semantic) =>
            {
                Some(last)
            }
            _ => None,
        }
    }
}

impl<'a> Visitor<'a> for ReturnVisitor<'_, 'a> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::ClassDef(ast::StmtClassDef { decorator_list, .. }) => {
                // Visit the decorators, etc.
                self.sibling = Some(stmt);
                for decorator in decorator_list {
                    visitor::walk_decorator(self, decorator);
                }

                // But don't recurse into the body.
                return;
            }
            Stmt::FunctionDef(ast::StmtFunctionDef {
                parameters,
                decorator_list,
                returns,
                ..
            }) => {
                // Visit the decorators, etc.
                self.sibling = Some(stmt);
                for decorator in decorator_list {
                    visitor::walk_decorator(self, decorator);
                }
                if let Some(returns) = returns {
                    visitor::walk_expr(self, returns);
                }
                visitor::walk_parameters(self, parameters);

                // But don't recurse into the body.
                return;
            }
            Stmt::CFunctionDef(ast::StmtCFunctionDef { payload, .. }) => {
                // Visit the decorators, return type and declarator.
                self.sibling = Some(stmt);
                for decorator in &payload.decorator_list {
                    visitor::walk_decorator(self, decorator);
                }
                if let Some(return_type) = payload.return_type.as_deref() {
                    visitor::walk_c_type(self, return_type);
                }
                visitor::walk_c_declarator(self, &payload.declarator);

                // But don't recurse into the body.
                return;
            }
            Stmt::Global(ast::StmtGlobal {
                names,
                range: _,
                node_index: _,
            })
            | Stmt::Nonlocal(ast::StmtNonlocal {
                names,
                range: _,
                node_index: _,
            }) if self.analysis == ReturnAnalysis::UnnecessaryAssign => {
                self.stack
                    .non_locals
                    .extend(names.iter().map(Identifier::as_str));
            }
            // Ex) `x: int`
            //
            // In a Cython source file, an annotation with an initializer, as in `x: float = 0`,
            // also sets the C type, so a later `x = v` converts the value just like `cdef double x`.
            Stmt::AnnAssign(ast::StmtAnnAssign { target, value, .. })
                if self.analysis == ReturnAnalysis::UnnecessaryAssign
                    && (value.is_none() || self.is_cython) =>
            {
                if let Expr::Name(name) = target.as_ref() {
                    self.stack.annotations.insert(name.id.as_str());
                }
            }
            // Ex) `cdef double x`
            //
            // Like an annotation, a C type converts (or checks) the value assigned to the
            // variable, so `x = v; return x` can't become `return v`.
            Stmt::CDecl(ast::StmtCDecl { payload, .. })
                if self.analysis == ReturnAnalysis::UnnecessaryAssign
                    && !payload.base_type.as_deref().is_none_or(is_object_c_type) =>
            {
                self.stack.annotations.extend(
                    payload
                        .declarators
                        .iter()
                        .filter_map(|declarator| declarator.name().map(Identifier::as_str)),
                );
            }
            Stmt::Return(stmt_return) => {
                if self.analysis == ReturnAnalysis::FunctionBody {
                    self.stack.returns.push(stmt_return);
                } else if let Some(returned) =
                    stmt_return.value.as_deref().and_then(Expr::as_name_expr)
                    && let Some(assignment) = self.preceding_assignment()
                {
                    self.stack.assignment_returns.push(AssignmentReturn {
                        assignment,
                        returned,
                        return_stmt: stmt,
                        enclosing_finally: self
                            .finally_suites
                            .iter()
                            .copied()
                            .filter(|suite| !suite.contains_range(stmt_return.range()))
                            .collect(),
                    });
                }
            }
            Stmt::If(ast::StmtIf {
                body,
                elif_else_clauses,
                ..
            }) if self.analysis == ReturnAnalysis::FunctionBody => {
                if let Some(first) = elif_else_clauses.first() {
                    self.stack.elifs_elses.push((body, first));
                }
            }
            _ => {}
        }

        self.sibling = Some(stmt);
        if self.analysis == ReturnAnalysis::UnnecessaryAssign
            && let Stmt::Try(try_stmt) = stmt
            && let Some(first) = try_stmt.finalbody.first()
            && let Some(last) = try_stmt.finalbody.last()
        {
            self.finally_suites
                .push(TextRange::new(first.start(), last.end()));
            visitor::walk_stmt(self, stmt);
            self.finally_suites.pop();
        } else {
            visitor::walk_stmt(self, stmt);
        }
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match expr {
            Expr::YieldFrom(_) | Expr::Yield(_) => {
                self.stack.is_generator = true;
            }
            _ => visitor::walk_expr(self, expr),
        }
    }

    fn visit_body(&mut self, body: &'a [Stmt]) {
        let sibling = self.sibling;
        self.sibling = None;
        visitor::walk_body(self, body);
        self.sibling = sibling;
    }
}

/// Returns `true` if the [`With`] statement is known to have a conditional body. In other words:
/// if the [`With`] statement's body may or may not run.
///
/// For example, in the following, it's unsafe to inline the `return` into the `with`, since if
/// `data.decode()` fails, the behavior of the program will differ. (As-is, the function will return
/// the input `data`; if we inline the `return`, the function will return `None`.)
///
/// ```python
/// def func(data):
///     with suppress(JSONDecoderError):
///         data = data.decode()
///     return data
/// ```
fn has_conditional_body(with: &ast::StmtWith, semantic: &SemanticModel) -> bool {
    with.items.iter().any(|item| {
        let ast::WithItem {
            context_expr: Expr::Call(ast::ExprCall { func, .. }),
            ..
        } = item
        else {
            return false;
        };
        semantic.matches_qualified_name(func, &["contextlib", "suppress"])
    })
}
