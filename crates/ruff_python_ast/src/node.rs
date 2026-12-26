use crate::visitor::source_order::SourceOrderVisitor;
use crate::{self as ast, Alias, AnyNodeRef, ArgOrKeyword, Expr, MatchCase, PatternKeyword};

impl ast::ElifElseClause {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::ElifElseClause {
            range: _,
            node_index: _,
            test,
            body,
        } = self;
        if let Some(test) = test {
            visitor.visit_expr(test);
        }
        visitor.visit_body(body);
    }
}

impl ast::ExprDict {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::ExprDict {
            items,
            range: _,
            node_index: _,
        } = self;

        for ast::DictItem { key, value } in items {
            if let Some(key) = key {
                visitor.visit_expr(key);
            }
            visitor.visit_expr(value);
        }
    }
}

impl ast::ExprBoolOp {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::ExprBoolOp {
            op,
            values,
            range: _,
            node_index: _,
        } = self;
        match values.as_slice() {
            [left, rest @ ..] => {
                visitor.visit_expr(left);
                visitor.visit_bool_op(op);
                for expr in rest {
                    visitor.visit_expr(expr);
                }
            }
            [] => {
                visitor.visit_bool_op(op);
            }
        }
    }
}

impl ast::ExprCompare {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        visitor.visit_expr(self.first_operand());
        for (_, op, right) in self.iter() {
            visitor.visit_cmp_op(op);
            visitor.visit_expr(right);
        }
    }
}

impl ast::InterpolatedStringFormatSpec {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        for element in &self.elements {
            visitor.visit_interpolated_string_element(element);
        }
    }
}

impl ast::InterpolatedElement {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::InterpolatedElement {
            expression,
            format_spec,
            ..
        } = self;
        visitor.visit_expr(expression);

        if let Some(format_spec) = format_spec {
            for spec_part in &format_spec.elements {
                visitor.visit_interpolated_string_element(spec_part);
            }
        }
    }
}

impl ast::InterpolatedStringLiteralElement {
    pub(crate) fn visit_source_order<'a, V>(&'a self, _visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::InterpolatedStringLiteralElement {
            range: _,
            node_index: _,
            value: _,
        } = self;
    }
}

impl ast::ExprFString {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::ExprFString {
            value,
            range: _,
            node_index: _,
        } = self;

        for f_string_part in value {
            match f_string_part {
                ast::FStringPartRef::Literal(string_literal) => {
                    visitor.visit_string_literal(string_literal);
                }
                ast::FStringPartRef::FString(f_string) => {
                    visitor.visit_f_string(f_string);
                }
            }
        }
    }
}

impl ast::ExprTString {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::ExprTString {
            value,
            range: _,
            node_index: _,
        } = self;

        for t_string in value {
            visitor.visit_t_string(t_string);
        }
    }
}

impl ast::ExprStringLiteral {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::ExprStringLiteral {
            value,
            range: _,
            node_index: _,
        } = self;

        for string_literal in value {
            visitor.visit_string_literal(string_literal);
        }
    }
}

impl ast::ExprBytesLiteral {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::ExprBytesLiteral {
            value,
            range: _,
            node_index: _,
        } = self;

        for bytes_literal in value {
            visitor.visit_bytes_literal(bytes_literal);
        }
    }
}

impl ast::ExceptHandler {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::ExceptHandler {
            is_star: _,
            range: _,
            node_index: _,
            type_,
            name,
            name_after_comma: _,
            cython_target,
            body,
        } = self;
        if let Some(expr) = type_ {
            visitor.visit_expr(expr);
        }

        if let Some(name) = name {
            visitor.visit_identifier(name);
        }

        if let Some(target) = cython_target {
            visitor.visit_expr(target);
        }

        visitor.visit_body(body);
    }
}

impl ast::PatternMatchMapping {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        for item in &self.items {
            match item {
                ast::MappingPatternItem::KeyPatternPair { key, pattern } => {
                    visitor.visit_expr(key);
                    visitor.visit_pattern(pattern);
                }
                ast::MappingPatternItem::Rest(identifier) => visitor.visit_identifier(identifier),
            }
        }
    }
}

impl ast::PatternArguments {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        for pattern_or_keyword in &self.items {
            match pattern_or_keyword {
                crate::PatternOrKeyword::Pattern(pattern) => visitor.visit_pattern(pattern),
                crate::PatternOrKeyword::Keyword(keyword) => {
                    visitor.visit_pattern_keyword(keyword);
                }
            }
        }
    }
}

impl ast::PatternKeyword {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let PatternKeyword {
            range: _,
            node_index: _,
            attr,
            pattern,
        } = self;

        visitor.visit_identifier(attr);
        visitor.visit_pattern(pattern);
    }
}

impl ast::Comprehension {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::Comprehension {
            range: _,
            node_index: _,
            target,
            iter,
            ifs,
            is_async: _,
        } = self;
        if !matches!(iter, Expr::CForFromBounds(bounds) if !bounds.payload.has_from) {
            visitor.visit_expr(target);
        }
        visitor.visit_expr(iter);

        for expr in ifs {
            visitor.visit_expr(expr);
        }
    }
}

impl ast::ExprCForFromBounds {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let payload = &self.payload;
        visitor.visit_expr(&payload.bound1);
        visitor.visit_identifier(&payload.name);
        visitor.visit_expr(&payload.bound2);
        if let Some(step) = &payload.step {
            visitor.visit_expr(step);
        }
    }
}

impl ast::Arguments {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        for arg_or_keyword in self.iter_source_order() {
            match arg_or_keyword {
                ArgOrKeyword::Arg(arg) => visitor.visit_expr(arg),
                ArgOrKeyword::Keyword(keyword) => visitor.visit_keyword(keyword),
            }
        }
    }
}

impl ast::Parameters {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        for parameter in self {
            visitor.visit_parameter(parameter);
        }
    }
}

impl ast::Parameter {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::Parameter {
            range: _,
            node_index: _,
            name,
            kind: _,
            annotation,
            default,
            cython,
        } = self;

        if let Some(cython) = cython {
            visitor.visit_c_parameter_type(cython);
        }
        visitor.visit_identifier(name);
        if let Some(expr) = annotation {
            visitor.visit_annotation(expr);
        }
        if let Some(expr) = default {
            visitor.visit_expr(expr);
        }
    }
}

impl ast::Keyword {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::Keyword {
            range: _,
            node_index: _,
            arg,
            value,
        } = self;

        if let Some(arg) = arg {
            visitor.visit_identifier(arg);
        }
        visitor.visit_expr(value);
    }
}

impl Alias {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::Alias {
            range: _,
            node_index: _,
            name,
            asname,
        } = self;

        visitor.visit_identifier(name);
        if let Some(asname) = asname {
            visitor.visit_identifier(asname);
        }
    }
}

impl ast::WithItem {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::WithItem {
            range: _,
            node_index: _,
            context_expr,
            optional_vars,
        } = self;

        visitor.visit_expr(context_expr);

        if let Some(expr) = optional_vars {
            visitor.visit_expr(expr);
        }
    }
}

impl ast::MatchCase {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::MatchCase {
            range: _,
            node_index: _,
            pattern,
            guard,
            body,
        } = self;

        visitor.visit_pattern(pattern);
        if let Some(expr) = guard {
            visitor.visit_expr(expr);
        }
        visitor.visit_body(body);
    }
}

impl ast::Decorator {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::Decorator {
            range: _,
            node_index: _,
            expression,
        } = self;

        visitor.visit_expr(expression);
    }
}

impl ast::TypeParams {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::TypeParams {
            range: _,
            node_index: _,
            type_params,
        } = self;

        for type_param in type_params {
            visitor.visit_type_param(type_param);
        }
    }
}

impl ast::TypeParam {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::TypeParam {
            range: _,
            node_index: _,
            kind: _,
            name,
            bound,
            default,
        } = self;

        visitor.visit_identifier(name);
        if let Some(bound) = bound {
            visitor.visit_expr(bound);
        }
        if let Some(default) = default {
            visitor.visit_expr(default);
        }
    }
}

impl ast::FString {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::FString {
            elements,
            range: _,
            node_index: _,
            flags: _,
        } = self;

        for fstring_element in elements {
            visitor.visit_interpolated_string_element(fstring_element);
        }
    }
}

impl ast::TString {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::TString {
            elements,
            range: _,
            node_index: _,
            flags: _,
        } = self;

        for tstring_element in elements {
            visitor.visit_interpolated_string_element(tstring_element);
        }
    }
}

impl ast::StringLiteral {
    #[inline]
    pub(crate) fn visit_source_order<'a, V>(&'a self, _visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::StringLiteral {
            range: _,
            node_index: _,
            value: _,
            flags: _,
        } = self;
    }
}

impl ast::BytesLiteral {
    #[inline]
    pub(crate) fn visit_source_order<'a, V>(&'a self, _visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::BytesLiteral {
            range: _,
            node_index: _,
            value: _,
            flags: _,
        } = self;
    }
}

impl ast::Identifier {
    #[inline]
    pub(crate) fn visit_source_order<'a, V>(&'a self, _visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::Identifier {
            range: _,
            node_index: _,
            id: _,
        } = self;
    }
}

impl<'a> AnyNodeRef<'a> {
    /// Compares two any node refs by their pointers (referential equality).
    pub fn ptr_eq(self, other: AnyNodeRef) -> bool {
        self.as_ptr().eq(&other.as_ptr()) && self.kind() == other.kind()
    }

    /// In our AST, only some alternative branches are represented as a node. This has historical
    /// reasons, e.g. we added a node for elif/else in if statements which was not originally
    /// present in the parser.
    pub const fn is_alternative_branch_with_node(self) -> bool {
        matches!(
            self,
            AnyNodeRef::ExceptHandler(_) | AnyNodeRef::ElifElseClause(_)
        )
    }

    /// The last child of the last branch, if the node has multiple branches.
    pub fn last_child_in_body(&self) -> Option<AnyNodeRef<'a>> {
        let body =
            match self {
                AnyNodeRef::StmtFunctionDef(ast::StmtFunctionDef { body, .. })
                | AnyNodeRef::StmtClassDef(ast::StmtClassDef { body, .. })
                | AnyNodeRef::StmtWith(ast::StmtWith { body, .. })
                | AnyNodeRef::MatchCase(MatchCase { body, .. })
                | AnyNodeRef::ExceptHandler(ast::ExceptHandler { body, .. })
                | AnyNodeRef::ElifElseClause(ast::ElifElseClause { body, .. }) => body,
                AnyNodeRef::StmtIf(ast::StmtIf {
                    body,
                    elif_else_clauses,
                    ..
                }) => elif_else_clauses.last().map_or(body, |clause| &clause.body),

                AnyNodeRef::StmtFor(ast::StmtFor { body, orelse, .. })
                | AnyNodeRef::StmtWhile(ast::StmtWhile { body, orelse, .. }) => {
                    if orelse.is_empty() { body } else { orelse }
                }

                AnyNodeRef::StmtMatch(ast::StmtMatch { cases, .. }) => {
                    return cases.last().map(AnyNodeRef::from);
                }

                // Cython's block statements. `cdef extern from "x.h":` and friends hold an
                // ordinary statement suite, but an `enum` body is a list of constants and a
                // `fused` body a list of types, so those two name their own last child.
                AnyNodeRef::StmtCDefBlock(ast::StmtCDefBlock { body, .. })
                | AnyNodeRef::StmtCExtern(ast::StmtCExtern { body, .. })
                | AnyNodeRef::StmtCWithTemplate(ast::StmtCWithTemplate { body, .. })
                | AnyNodeRef::StmtCFunctionDef(ast::StmtCFunctionDef { body, .. })
                | AnyNodeRef::StmtCProperty(ast::StmtCProperty { body, .. }) => body,

                AnyNodeRef::StmtCompileTimeIf(ast::StmtCompileTimeIf {
                    body,
                    elif_else_clauses,
                    ..
                }) => elif_else_clauses.last().map_or(body, |clause| &clause.body),

                AnyNodeRef::StmtCForFrom(ast::StmtCForFrom { body, orelse, .. }) => {
                    if orelse.is_empty() { body } else { orelse }
                }

                AnyNodeRef::StmtCClassDef(ast::StmtCClassDef { payload, body, .. }) => {
                    if payload.has_body { body } else { return None }
                }

                AnyNodeRef::StmtCStruct(ast::StmtCStruct { payload, body, .. }) => {
                    if payload.has_body { body } else { return None }
                }

                AnyNodeRef::StmtCppClass(ast::StmtCppClass { payload, body, .. }) => {
                    if payload.has_body { body } else { return None }
                }

                AnyNodeRef::StmtCEnum(ast::StmtCEnum { payload, .. }) => {
                    // `cdef enum: A, B` has no indented body for a comment to end up after.
                    if payload.single_line {
                        return None;
                    }
                    return payload.items.last().map(AnyNodeRef::from);
                }

                AnyNodeRef::StmtCFused(ast::StmtCFused { types, .. }) => {
                    return types.last().map(AnyNodeRef::from);
                }

                AnyNodeRef::StmtTry(ast::StmtTry {
                    body,
                    handlers,
                    orelse,
                    finalbody,
                    ..
                }) => {
                    if finalbody.is_empty() {
                        if orelse.is_empty() {
                            if handlers.is_empty() {
                                body
                            } else {
                                return handlers.last().map(AnyNodeRef::from);
                            }
                        } else {
                            orelse
                        }
                    } else {
                        finalbody
                    }
                }

                // Not a node that contains an indented child node.
                _ => return None,
            };

        body.last().map(AnyNodeRef::from)
    }

    /// Check if the given statement is the first statement after the colon of a branch, be it in if
    /// statements, for statements, after each part of a try-except-else-finally or function/class
    /// definitions.
    ///
    ///
    /// ```python
    /// if True:    <- has body
    ///     a       <- first statement
    ///     b
    /// elif b:     <- has body
    ///     c       <- first statement
    ///     d
    /// else:       <- has body
    ///     e       <- first statement
    ///     f
    ///
    /// class:      <- has body
    ///     a: int  <- first statement
    ///     b: int
    ///
    /// ```
    ///
    /// For nodes with multiple bodies, we check all bodies that don't have their own node. For
    /// try-except-else-finally, each except branch has it's own node, so for the `StmtTry`, we check
    /// the `try:`, `else:` and `finally:`, bodies, while `ExceptHandler` has it's own
    /// check. For for-else and while-else, we check both branches for the whole statement.
    ///
    /// ```python
    /// try:        <- has body (a)
    ///     6/8     <- first statement (a)
    ///     1/0
    /// except:     <- has body (b)
    ///     a       <- first statement (b)
    ///     b
    /// else:
    ///     c       <- first statement (a)
    ///     d
    /// finally:
    ///     e       <- first statement (a)
    ///     f
    /// ```
    pub fn is_first_statement_in_body(&self, body: AnyNodeRef) -> bool {
        match body {
            AnyNodeRef::StmtFor(ast::StmtFor { body, orelse, .. })
            | AnyNodeRef::StmtWhile(ast::StmtWhile { body, orelse, .. })
            | AnyNodeRef::StmtCForFrom(ast::StmtCForFrom { body, orelse, .. }) => {
                are_same_optional(*self, body.first()) || are_same_optional(*self, orelse.first())
            }

            AnyNodeRef::StmtTry(ast::StmtTry {
                body,
                orelse,
                finalbody,
                ..
            }) => {
                are_same_optional(*self, body.first())
                    || are_same_optional(*self, orelse.first())
                    || are_same_optional(*self, finalbody.first())
            }

            AnyNodeRef::StmtIf(ast::StmtIf { body, .. })
            | AnyNodeRef::StmtCompileTimeIf(ast::StmtCompileTimeIf { body, .. })
            | AnyNodeRef::ElifElseClause(ast::ElifElseClause { body, .. })
            | AnyNodeRef::StmtWith(ast::StmtWith { body, .. })
            | AnyNodeRef::StmtCWithTemplate(ast::StmtCWithTemplate { body, .. })
            | AnyNodeRef::StmtCDefBlock(ast::StmtCDefBlock { body, .. })
            | AnyNodeRef::StmtCExtern(ast::StmtCExtern { body, .. })
            | AnyNodeRef::StmtCFunctionDef(ast::StmtCFunctionDef { body, .. })
            | AnyNodeRef::StmtCClassDef(ast::StmtCClassDef { body, .. })
            | AnyNodeRef::StmtCProperty(ast::StmtCProperty { body, .. })
            | AnyNodeRef::StmtCStruct(ast::StmtCStruct { body, .. })
            | AnyNodeRef::StmtCppClass(ast::StmtCppClass { body, .. })
            | AnyNodeRef::ExceptHandler(ast::ExceptHandler { body, .. })
            | AnyNodeRef::MatchCase(MatchCase { body, .. })
            | AnyNodeRef::StmtFunctionDef(ast::StmtFunctionDef { body, .. })
            | AnyNodeRef::StmtClassDef(ast::StmtClassDef { body, .. }) => {
                are_same_optional(*self, body.first())
            }

            AnyNodeRef::StmtMatch(ast::StmtMatch { cases, .. }) => {
                are_same_optional(*self, cases.first())
            }

            _ => false,
        }
    }

    /// Returns `true` if `statement` is the first statement in an alternate `body` (e.g. the else of an if statement)
    pub fn is_first_statement_in_alternate_body(&self, body: AnyNodeRef) -> bool {
        match body {
            AnyNodeRef::StmtFor(ast::StmtFor { orelse, .. })
            | AnyNodeRef::StmtWhile(ast::StmtWhile { orelse, .. })
            | AnyNodeRef::StmtCForFrom(ast::StmtCForFrom { orelse, .. }) => {
                are_same_optional(*self, orelse.first())
            }

            AnyNodeRef::StmtTry(ast::StmtTry {
                handlers,
                orelse,
                finalbody,
                ..
            }) => {
                are_same_optional(*self, handlers.first())
                    || are_same_optional(*self, orelse.first())
                    || are_same_optional(*self, finalbody.first())
            }

            AnyNodeRef::StmtIf(ast::StmtIf {
                elif_else_clauses, ..
            }) => are_same_optional(*self, elif_else_clauses.first()),
            AnyNodeRef::StmtCompileTimeIf(ast::StmtCompileTimeIf {
                elif_else_clauses, ..
            }) => are_same_optional(*self, elif_else_clauses.first()),
            _ => false,
        }
    }
}

/// Returns `true` if `right` is `Some` and `left` and `right` are referentially equal.
fn are_same_optional<'a, T>(left: AnyNodeRef, right: Option<T>) -> bool
where
    T: Into<AnyNodeRef<'a>>,
{
    right.is_some_and(|right| left.ptr_eq(right.into()))
}

// The Cython statements below keep most of their data in a boxed payload so that the `Stmt` enum
// does not grow for Python-only callers. The generator cannot see through that box, so their
// source-order traversals are written by hand here.

impl ast::StmtCDecl {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::StmtCDecl {
            range: _,
            node_index: _,
            payload,
        } = self;
        let ast::CDeclPayload {
            base_type,
            declarators,
            decorator_list,
            kind: _,
            visibility: _,
            api: _,
            inline_count: _,
        } = &**payload;

        for decorator in decorator_list {
            visitor.visit_decorator(decorator);
        }
        if let Some(base_type) = base_type {
            visitor.visit_c_type(base_type);
        }
        for declarator in declarators {
            visitor.visit_c_declarator(declarator);
        }
    }
}

impl ast::StmtCFunctionDef {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::StmtCFunctionDef {
            range: _,
            node_index: _,
            payload,
            body,
        } = self;
        let ast::CFunctionDefPayload {
            return_type,
            declarator,
            decorator_list,
            kind: _,
            visibility: _,
            api: _,
            inline_count: _,
        } = &**payload;

        for decorator in decorator_list {
            visitor.visit_decorator(decorator);
        }
        if let Some(return_type) = return_type {
            visitor.visit_c_type(return_type);
        }
        visitor.visit_c_declarator(declarator);
        visitor.visit_body(body);
    }
}

impl ast::StmtCExtern {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::StmtCExtern {
            range: _,
            node_index: _,
            payload,
            body,
        } = self;
        let ast::CExternPayload {
            include_file,
            namespace,
            verbatim,
            nogil: _,
            is_legacy_import: _,
        } = &**payload;

        if let Some(include_file) = include_file {
            visitor.visit_c_path_literal(include_file);
        }
        if let Some(namespace) = namespace {
            visitor.visit_string_literal(namespace);
        }
        if let Some(verbatim) = verbatim {
            visit_string_literal_expr(visitor, verbatim);
        }
        visitor.visit_body(body);
    }
}

impl ast::StmtCStruct {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::StmtCStruct {
            range: _,
            node_index: _,
            payload,
            body,
        } = self;
        let ast::CStructPayload {
            decorator_list,
            name,
            cname,
            kind: _,
            packed: _,
            visibility: _,
            api: _,
            is_ctypedef: _,
            has_body: _,
        } = &**payload;

        for decorator in decorator_list {
            visitor.visit_decorator(decorator);
        }

        visitor.visit_identifier(name);
        if let Some(cname) = cname {
            visitor.visit_string_literal(cname);
        }
        visitor.visit_body(body);
    }
}

impl ast::StmtCEnum {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::StmtCEnum {
            range: _,
            node_index: _,
            payload,
        } = self;
        let ast::CEnumPayload {
            decorator_list,
            name,
            cname,
            underlying_type,
            items,
            doc,
            scoped_kind: _,
            create_wrapper: _,
            single_line: _,
            visibility: _,
            api: _,
            is_ctypedef: _,
        } = &**payload;

        for decorator in decorator_list {
            visitor.visit_decorator(decorator);
        }

        if let Some(name) = name {
            visitor.visit_identifier(name);
        }
        if let Some(cname) = cname {
            visitor.visit_string_literal(cname);
        }
        if let Some(underlying_type) = underlying_type {
            visitor.visit_c_type(underlying_type);
        }
        if let Some(doc) = doc {
            visit_string_literal_expr(visitor, doc);
        }
        for item in items {
            visitor.visit_c_enum_item(item);
        }
    }
}

impl ast::StmtCppClass {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::StmtCppClass {
            range: _,
            node_index: _,
            payload,
            body,
        } = self;
        let ast::CppClassPayload {
            decorator_list,
            name,
            cname,
            templates,
            bases,
            nogil: _,
            has_body: _,
        } = &**payload;

        for decorator in decorator_list {
            visitor.visit_decorator(decorator);
        }

        visitor.visit_identifier(name);
        if let Some(cname) = cname {
            visitor.visit_string_literal(cname);
        }
        for template in templates.iter().flatten() {
            visitor.visit_c_template_param(template);
        }
        for base in bases {
            visitor.visit_c_type_id(base);
        }
        visitor.visit_body(body);
    }
}

impl ast::StmtCClassDef {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::StmtCClassDef {
            range: _,
            node_index: _,
            payload,
            body,
        } = self;
        let ast::CClassDefPayload {
            module_path,
            name,
            as_name,
            bases,
            options,
            decorator_list,
            visibility: _,
            api: _,
            is_ctypedef: _,
            has_body: _,
        } = &**payload;

        for decorator in decorator_list {
            visitor.visit_decorator(decorator);
        }
        for segment in module_path {
            visitor.visit_identifier(segment);
        }
        visitor.visit_identifier(name);
        if let Some(as_name) = as_name {
            visitor.visit_identifier(as_name);
        }
        for base in bases {
            visitor.visit_c_type_id(base);
        }
        if let Some(options) = options {
            visitor.visit_c_class_options(options);
        }
        visitor.visit_body(body);
    }
}

impl ast::StmtCForFrom {
    pub(crate) fn visit_source_order<'a, V>(&'a self, visitor: &mut V)
    where
        V: SourceOrderVisitor<'a> + ?Sized,
    {
        let ast::StmtCForFrom {
            range: _,
            node_index: _,
            payload,
            body,
            orelse,
        } = self;
        let ast::CForFromPayload {
            target,
            bound1,
            relation1: _,
            bound2,
            relation2: _,
            step,
            has_from,
        } = &**payload;

        // `for i from 0 <= i < n:` writes the loop variable twice, once after `for` and once
        // between the two bounds, and the AST stores it only once. The long form records the
        // occurrence after `for`, so the target precedes the first bound; the short form
        // `for 0 <= i < n:` has only the middle occurrence, which follows it.
        if *has_from {
            visitor.visit_expr(target);
            visitor.visit_expr(bound1);
        } else {
            visitor.visit_expr(bound1);
            visitor.visit_expr(target);
        }
        visitor.visit_expr(bound2);
        if let Some(step) = step {
            visitor.visit_expr(step);
        }
        visitor.visit_body(body);
        visitor.visit_body(orelse);
    }
}

/// Visits a string expression stored directly on a Cython payload rather than as an [`Expr`],
/// such as the C code block of a `cdef extern from` body.
fn visit_string_literal_expr<'a, V>(visitor: &mut V, string: &'a ast::ExprStringLiteral)
where
    V: SourceOrderVisitor<'a> + ?Sized,
{
    let node = AnyNodeRef::from(string);
    if visitor.enter_node(node).is_traverse() {
        string.visit_source_order(visitor);
    }
    visitor.leave_node(node);
}
