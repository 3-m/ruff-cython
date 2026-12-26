use crate::{
    self as ast, Alias, Arguments, BoolOp, BytesLiteral, CDeclarator, CExceptionKind,
    CSizeofOperand, CType, CTypeArgument, CmpOp, Comprehension, Decorator, ElifElseClause,
    ExceptHandler, Expr, ExprContext, FString, InterpolatedStringElement, Keyword, MatchCase,
    Operator, Parameter, Parameters, Pattern, PatternArguments, PatternKeyword, Stmt,
    StringLiteral, TString, TypeParam, TypeParams, UnaryOp, WithItem,
};

/// A trait for transforming ASTs. Visits all nodes in the AST recursively in evaluation-order.
pub trait Transformer {
    fn visit_stmt(&self, stmt: &mut Stmt) {
        walk_stmt(self, stmt);
    }
    fn visit_annotation(&self, expr: &mut Expr) {
        walk_annotation(self, expr);
    }
    fn visit_decorator(&self, decorator: &mut Decorator) {
        walk_decorator(self, decorator);
    }
    fn visit_expr(&self, expr: &mut Expr) {
        walk_expr(self, expr);
    }
    fn visit_expr_context(&self, expr_context: &mut ExprContext) {
        walk_expr_context(self, expr_context);
    }
    fn visit_bool_op(&self, bool_op: &mut BoolOp) {
        walk_bool_op(self, bool_op);
    }
    fn visit_operator(&self, operator: &mut Operator) {
        walk_operator(self, operator);
    }
    fn visit_unary_op(&self, unary_op: &mut UnaryOp) {
        walk_unary_op(self, unary_op);
    }
    fn visit_cmp_op(&self, cmp_op: &mut CmpOp) {
        walk_cmp_op(self, cmp_op);
    }
    fn visit_comprehension(&self, comprehension: &mut Comprehension) {
        walk_comprehension(self, comprehension);
    }
    fn visit_except_handler(&self, except_handler: &mut ExceptHandler) {
        walk_except_handler(self, except_handler);
    }
    fn visit_arguments(&self, arguments: &mut Arguments) {
        walk_arguments(self, arguments);
    }
    fn visit_parameters(&self, parameters: &mut Parameters) {
        walk_parameters(self, parameters);
    }
    /// Visits the annotation. [`walk_parameters`] visits all defaults before the first annotation.
    fn visit_parameter(&self, parameter: &mut Parameter) {
        walk_parameter(self, parameter);
    }
    fn visit_keyword(&self, keyword: &mut Keyword) {
        walk_keyword(self, keyword);
    }
    fn visit_alias(&self, alias: &mut Alias) {
        walk_alias(self, alias);
    }
    fn visit_with_item(&self, with_item: &mut WithItem) {
        walk_with_item(self, with_item);
    }
    fn visit_type_params(&self, type_params: &mut TypeParams) {
        walk_type_params(self, type_params);
    }
    fn visit_type_param(&self, type_param: &mut TypeParam) {
        walk_type_param(self, type_param);
    }
    fn visit_match_case(&self, match_case: &mut MatchCase) {
        walk_match_case(self, match_case);
    }
    fn visit_pattern(&self, pattern: &mut Pattern) {
        walk_pattern(self, pattern);
    }
    fn visit_pattern_arguments(&self, pattern_arguments: &mut PatternArguments) {
        walk_pattern_arguments(self, pattern_arguments);
    }
    fn visit_pattern_keyword(&self, pattern_keyword: &mut PatternKeyword) {
        walk_pattern_keyword(self, pattern_keyword);
    }
    fn visit_body(&self, body: &mut [Stmt]) {
        walk_body(self, body);
    }
    fn visit_elif_else_clause(&self, elif_else_clause: &mut ElifElseClause) {
        walk_elif_else_clause(self, elif_else_clause);
    }
    fn visit_f_string(&self, f_string: &mut FString) {
        walk_f_string(self, f_string);
    }
    fn visit_interpolated_string_element(
        &self,
        interpolated_string_element: &mut InterpolatedStringElement,
    ) {
        walk_interpolated_string_element(self, interpolated_string_element);
    }
    fn visit_t_string(&self, t_string: &mut TString) {
        walk_t_string(self, t_string);
    }
    fn visit_string_literal(&self, string_literal: &mut StringLiteral) {
        walk_string_literal(self, string_literal);
    }
    fn visit_bytes_literal(&self, bytes_literal: &mut BytesLiteral) {
        walk_bytes_literal(self, bytes_literal);
    }
    fn visit_c_type(&self, c_type: &mut CType) {
        walk_c_type(self, c_type);
    }
    fn visit_c_declarator(&self, c_declarator: &mut CDeclarator) {
        walk_c_declarator(self, c_declarator);
    }
}

pub fn walk_body<V: Transformer + ?Sized>(visitor: &V, body: &mut [Stmt]) {
    for stmt in body {
        visitor.visit_stmt(stmt);
    }
}

pub fn walk_elif_else_clause<V: Transformer + ?Sized>(
    visitor: &V,
    elif_else_clause: &mut ElifElseClause,
) {
    if let Some(test) = &mut elif_else_clause.test {
        visitor.visit_expr(test);
    }
    visitor.visit_body(&mut elif_else_clause.body);
}

pub fn walk_stmt<V: Transformer + ?Sized>(visitor: &V, stmt: &mut Stmt) {
    match stmt {
        Stmt::FunctionDef(ast::StmtFunctionDef {
            parameters,
            body,
            decorator_list,
            returns,
            type_params,
            ..
        }) => {
            for decorator in decorator_list {
                visitor.visit_decorator(decorator);
            }
            if let Some(type_params) = type_params {
                visitor.visit_type_params(type_params);
            }
            visitor.visit_parameters(parameters);
            if let Some(expr) = returns {
                visitor.visit_annotation(expr);
            }
            visitor.visit_body(body);
        }
        Stmt::ClassDef(ast::StmtClassDef {
            arguments,
            body,
            decorator_list,
            type_params,
            ..
        }) => {
            for decorator in decorator_list {
                visitor.visit_decorator(decorator);
            }
            if let Some(type_params) = type_params {
                visitor.visit_type_params(type_params);
            }
            if let Some(arguments) = arguments {
                visitor.visit_arguments(arguments);
            }
            visitor.visit_body(body);
        }
        Stmt::Return(ast::StmtReturn {
            value,
            range: _,
            node_index: _,
        }) => {
            if let Some(expr) = value {
                visitor.visit_expr(expr);
            }
        }
        Stmt::Delete(ast::StmtDelete {
            targets,
            range: _,
            node_index: _,
        }) => {
            for expr in targets {
                visitor.visit_expr(expr);
            }
        }
        Stmt::TypeAlias(ast::StmtTypeAlias {
            range: _,
            node_index: _,
            name,
            type_params,
            value,
        }) => {
            visitor.visit_expr(value);
            if let Some(type_params) = type_params {
                visitor.visit_type_params(type_params);
            }
            visitor.visit_expr(name);
        }
        Stmt::Assign(ast::StmtAssign { targets, value, .. }) => {
            visitor.visit_expr(value);
            for expr in targets {
                visitor.visit_expr(expr);
            }
        }
        Stmt::AugAssign(ast::StmtAugAssign {
            target,
            op,
            value,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_expr(value);
            visitor.visit_operator(op);
            visitor.visit_expr(target);
        }
        Stmt::AnnAssign(ast::StmtAnnAssign {
            target,
            annotation,
            value,
            ..
        }) => {
            if let Some(expr) = value {
                visitor.visit_expr(expr);
            }
            visitor.visit_annotation(annotation);
            visitor.visit_expr(target);
        }
        Stmt::For(ast::StmtFor {
            target,
            iter,
            body,
            orelse,
            ..
        }) => {
            visitor.visit_expr(iter);
            visitor.visit_expr(target);
            visitor.visit_body(body);
            visitor.visit_body(orelse);
        }
        Stmt::While(ast::StmtWhile {
            test,
            body,
            orelse,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_expr(test);
            visitor.visit_body(body);
            visitor.visit_body(orelse);
        }
        Stmt::If(ast::StmtIf {
            test,
            body,
            elif_else_clauses,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_expr(test);
            visitor.visit_body(body);
            for clause in elif_else_clauses {
                visitor.visit_elif_else_clause(clause);
            }
        }
        Stmt::With(ast::StmtWith { items, body, .. }) => {
            for with_item in items {
                visitor.visit_with_item(with_item);
            }
            visitor.visit_body(body);
        }
        Stmt::Match(ast::StmtMatch {
            subject,
            cases,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_expr(subject);
            for match_case in cases {
                visitor.visit_match_case(match_case);
            }
        }
        Stmt::Raise(ast::StmtRaise {
            exc,
            cause,
            range: _,
            node_index: _,
        }) => {
            if let Some(expr) = exc {
                visitor.visit_expr(expr);
            }
            if let Some(expr) = cause {
                visitor.visit_expr(expr);
            }
        }
        Stmt::Try(ast::StmtTry {
            body,
            handlers,
            orelse,
            finalbody,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_body(body);
            for except_handler in handlers {
                visitor.visit_except_handler(except_handler);
            }
            visitor.visit_body(orelse);
            visitor.visit_body(finalbody);
        }
        Stmt::Assert(ast::StmtAssert {
            test,
            msg,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_expr(test);
            if let Some(expr) = msg {
                visitor.visit_expr(expr);
            }
        }
        Stmt::Import(ast::StmtImport {
            names,
            is_lazy: _,
            range: _,
            node_index: _,
        }) => {
            for alias in names {
                visitor.visit_alias(alias);
            }
        }
        Stmt::ImportFrom(ast::StmtImportFrom { names, .. }) => {
            for alias in names {
                visitor.visit_alias(alias);
            }
        }
        Stmt::CImport(ast::StmtCImport { names, .. }) => {
            for alias in names {
                visitor.visit_alias(alias);
            }
        }
        Stmt::CImportFrom(ast::StmtCImportFrom { names, .. }) => {
            for alias in names {
                visitor.visit_alias(alias);
            }
        }
        Stmt::COpaque(_) => {}
        Stmt::CDecl(ast::StmtCDecl { payload, .. }) => {
            for decorator in &mut payload.decorator_list {
                visitor.visit_decorator(decorator);
            }
            if let Some(base_type) = &mut payload.base_type {
                visitor.visit_c_type(base_type);
            }
            for declarator in &mut payload.declarators {
                visitor.visit_c_declarator(declarator);
            }
        }
        Stmt::CFunctionDef(ast::StmtCFunctionDef { payload, body, .. }) => {
            for decorator in &mut payload.decorator_list {
                visitor.visit_decorator(decorator);
            }
            if let Some(return_type) = &mut payload.return_type {
                visitor.visit_c_type(return_type);
            }
            visitor.visit_c_declarator(&mut payload.declarator);
            visitor.visit_body(body);
        }
        Stmt::CDefBlock(ast::StmtCDefBlock { body, .. })
        | Stmt::CExtern(ast::StmtCExtern { body, .. })
        | Stmt::CStruct(ast::StmtCStruct { body, .. })
        | Stmt::CProperty(ast::StmtCProperty { body, .. })
        | Stmt::CWithTemplate(ast::StmtCWithTemplate { body, .. }) => visitor.visit_body(body),
        Stmt::CTypedef(ast::StmtCTypedef {
            base_type,
            declarators,
            ..
        }) => {
            visitor.visit_c_type(base_type);
            for declarator in declarators {
                visitor.visit_c_declarator(declarator);
            }
        }
        Stmt::CEnum(ast::StmtCEnum { payload, .. }) => {
            if let Some(underlying_type) = &mut payload.underlying_type {
                visitor.visit_c_type(underlying_type);
            }
            for item in &mut payload.items {
                if let Some(value) = &mut item.value {
                    visitor.visit_expr(value);
                }
            }
        }
        Stmt::CFused(ast::StmtCFused { types, .. }) => {
            for type_id in types {
                if let Some(base_type) = &mut type_id.base_type {
                    visitor.visit_c_type(base_type);
                }
                visitor.visit_c_declarator(&mut type_id.declarator);
            }
        }
        Stmt::CppClass(ast::StmtCppClass { payload, body, .. }) => {
            for base in &mut payload.bases {
                if let Some(base_type) = &mut base.base_type {
                    visitor.visit_c_type(base_type);
                }
                visitor.visit_c_declarator(&mut base.declarator);
            }
            visitor.visit_body(body);
        }
        Stmt::CClassDef(ast::StmtCClassDef { payload, body, .. }) => {
            for decorator in &mut payload.decorator_list {
                visitor.visit_decorator(decorator);
            }
            for base in &mut payload.bases {
                if let Some(base_type) = &mut base.base_type {
                    visitor.visit_c_type(base_type);
                }
                visitor.visit_c_declarator(&mut base.declarator);
            }
            visitor.visit_body(body);
        }
        Stmt::CInclude(_) => {}
        Stmt::CompileTimeDef(ast::StmtCompileTimeDef { value, .. }) => visitor.visit_expr(value),
        Stmt::CompileTimeIf(ast::StmtCompileTimeIf {
            test,
            body,
            elif_else_clauses,
            ..
        }) => {
            visitor.visit_expr(test);
            visitor.visit_body(body);
            for clause in elif_else_clauses {
                visitor.visit_elif_else_clause(clause);
            }
        }
        Stmt::CForFrom(ast::StmtCForFrom {
            payload,
            body,
            orelse,
            ..
        }) => {
            visitor.visit_expr(&mut payload.bound1);
            visitor.visit_expr(&mut payload.bound2);
            if let Some(step) = &mut payload.step {
                visitor.visit_expr(step);
            }
            visitor.visit_expr(&mut payload.target);
            visitor.visit_body(body);
            visitor.visit_body(orelse);
        }
        Stmt::Global(_) => {}
        Stmt::Nonlocal(_) => {}
        Stmt::Expr(ast::StmtExpr {
            value,
            range: _,
            node_index: _,
        }) => visitor.visit_expr(value),
        Stmt::Pass(_) | Stmt::Break(_) | Stmt::Continue(_) | Stmt::IpyEscapeCommand(_) => {}
    }
}

pub fn walk_annotation<V: Transformer + ?Sized>(visitor: &V, expr: &mut Expr) {
    visitor.visit_expr(expr);
}

pub fn walk_decorator<V: Transformer + ?Sized>(visitor: &V, decorator: &mut Decorator) {
    visitor.visit_expr(&mut decorator.expression);
}

pub fn walk_expr<V: Transformer + ?Sized>(visitor: &V, expr: &mut Expr) {
    match expr {
        Expr::BoolOp(ast::ExprBoolOp {
            op,
            values,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_bool_op(op);
            for expr in values {
                visitor.visit_expr(expr);
            }
        }
        Expr::Named(ast::ExprNamed {
            target,
            value,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_expr(value);
            visitor.visit_expr(target);
        }
        Expr::BinOp(ast::ExprBinOp {
            left,
            op,
            right,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_expr(left);
            visitor.visit_operator(op);
            visitor.visit_expr(right);
        }
        Expr::UnaryOp(ast::ExprUnaryOp {
            op,
            operand,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_unary_op(op);
            visitor.visit_expr(operand);
        }
        Expr::Lambda(ast::ExprLambda {
            parameters,
            body,
            range: _,
            node_index: _,
        }) => {
            if let Some(parameters) = parameters {
                visitor.visit_parameters(parameters);
            }
            visitor.visit_expr(body);
        }
        Expr::If(ast::ExprIf {
            test,
            body,
            orelse,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_expr(test);
            visitor.visit_expr(body);
            visitor.visit_expr(orelse);
        }
        Expr::Dict(ast::ExprDict {
            items,
            range: _,
            node_index: _,
        }) => {
            for ast::DictItem { key, value } in items {
                if let Some(key) = key {
                    visitor.visit_expr(key);
                }
                visitor.visit_expr(value);
            }
        }
        Expr::Set(ast::ExprSet {
            elts,
            range: _,
            node_index: _,
        }) => {
            for expr in elts {
                visitor.visit_expr(expr);
            }
        }
        Expr::ListComp(ast::ExprListComp {
            elt,
            generators,
            range: _,
            node_index: _,
        }) => {
            for comprehension in generators {
                visitor.visit_comprehension(comprehension);
            }
            visitor.visit_expr(elt);
        }
        Expr::SetComp(ast::ExprSetComp {
            elt,
            generators,
            range: _,
            node_index: _,
        }) => {
            for comprehension in generators {
                visitor.visit_comprehension(comprehension);
            }
            visitor.visit_expr(elt);
        }
        Expr::DictComp(ast::ExprDictComp {
            key,
            value,
            generators,
            range: _,
            node_index: _,
        }) => {
            for comprehension in generators {
                visitor.visit_comprehension(comprehension);
            }
            if let Some(key) = key {
                visitor.visit_expr(key);
            }
            visitor.visit_expr(value);
        }
        Expr::Generator(ast::ExprGenerator {
            elt,
            generators,
            range: _,
            node_index: _,
            parenthesized: _,
        }) => {
            for comprehension in generators {
                visitor.visit_comprehension(comprehension);
            }
            visitor.visit_expr(elt);
        }
        Expr::Await(ast::ExprAwait {
            value,
            range: _,
            node_index: _,
        }) => visitor.visit_expr(value),
        Expr::Yield(ast::ExprYield {
            value,
            range: _,
            node_index: _,
        }) => {
            if let Some(expr) = value {
                visitor.visit_expr(expr);
            }
        }
        Expr::YieldFrom(ast::ExprYieldFrom {
            value,
            range: _,
            node_index: _,
        }) => visitor.visit_expr(value),
        Expr::Compare(ast::ExprCompare {
            ops,
            operands,
            range: _,
            node_index: _,
        }) => {
            if let Some((left, comparators)) = operands.split_first_mut() {
                visitor.visit_expr(left);
                for cmp_op in &mut **ops {
                    visitor.visit_cmp_op(cmp_op);
                }
                for expr in comparators {
                    visitor.visit_expr(expr);
                }
            }
        }
        Expr::Call(ast::ExprCall {
            func,
            arguments,
            range_start: _,
            node_index: _,
        }) => {
            visitor.visit_expr(func);
            visitor.visit_arguments(arguments);
        }
        Expr::FString(ast::ExprFString { value, .. }) => {
            for f_string_part in value.iter_mut() {
                match f_string_part {
                    ast::FStringPartMut::Literal(string_literal) => {
                        visitor.visit_string_literal(string_literal);
                    }
                    ast::FStringPartMut::FString(f_string) => {
                        visitor.visit_f_string(f_string);
                    }
                }
            }
        }
        Expr::TString(ast::ExprTString { value, .. }) => {
            for t_string in value.iter_mut() {
                visitor.visit_t_string(t_string);
            }
        }
        Expr::StringLiteral(ast::ExprStringLiteral { value, .. }) => {
            for string_literal in value.iter_mut() {
                visitor.visit_string_literal(string_literal);
            }
        }
        Expr::BytesLiteral(ast::ExprBytesLiteral { value, .. }) => {
            for bytes_literal in value.iter_mut() {
                visitor.visit_bytes_literal(bytes_literal);
            }
        }
        Expr::NumberLiteral(_)
        | Expr::BooleanLiteral(_)
        | Expr::NoneLiteral(_)
        | Expr::EllipsisLiteral(_) => {}
        Expr::Attribute(ast::ExprAttribute { value, ctx, .. }) => {
            visitor.visit_expr(value);
            visitor.visit_expr_context(ctx);
        }
        Expr::Subscript(ast::ExprSubscript {
            value,
            slice,
            ctx,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_expr(value);
            visitor.visit_expr(slice);
            visitor.visit_expr_context(ctx);
        }
        Expr::Starred(ast::ExprStarred {
            value,
            ctx,
            range: _,
            node_index: _,
        }) => {
            visitor.visit_expr(value);
            visitor.visit_expr_context(ctx);
        }
        Expr::Name(ast::ExprName { ctx, .. }) => {
            visitor.visit_expr_context(ctx);
        }
        Expr::List(ast::ExprList {
            elts,
            ctx,
            range: _,
            node_index: _,
        }) => {
            for expr in elts {
                visitor.visit_expr(expr);
            }
            visitor.visit_expr_context(ctx);
        }
        Expr::Tuple(ast::ExprTuple {
            elts,
            ctx,
            range: _,
            node_index: _,
            parenthesized: _,
        }) => {
            for expr in elts {
                visitor.visit_expr(expr);
            }
            visitor.visit_expr_context(ctx);
        }
        Expr::Slice(ast::ExprSlice {
            lower,
            upper,
            step,
            range: _,
            node_index: _,
        }) => {
            if let Some(expr) = lower {
                visitor.visit_expr(expr);
            }
            if let Some(expr) = upper {
                visitor.visit_expr(expr);
            }
            if let Some(expr) = step {
                visitor.visit_expr(expr);
            }
        }
        Expr::IpyEscapeCommand(_) => {}
        Expr::CCast(ast::ExprCCast {
            base_type,
            declarator,
            value,
            ..
        }) => {
            visitor.visit_c_type(base_type);
            visitor.visit_c_declarator(declarator);
            visitor.visit_expr(value);
        }
        Expr::CSizeof(ast::ExprCSizeof { operand, .. }) => match &mut **operand {
            CSizeofOperand::Type(type_id) => {
                if let Some(base_type) = &mut type_id.base_type {
                    visitor.visit_c_type(base_type);
                }
                visitor.visit_c_declarator(&mut type_id.declarator);
            }
            CSizeofOperand::Value(value) => visitor.visit_expr(value),
        },
        Expr::CAddressOf(ast::ExprCAddressOf { operand, .. })
        | Expr::CBackquote(ast::ExprCBackquote { operand, .. }) => visitor.visit_expr(operand),
        Expr::CNew(ast::ExprCNew {
            base_type,
            arguments,
            ..
        }) => {
            visitor.visit_c_type(base_type);
            visitor.visit_arguments(arguments);
        }
        Expr::CNull(_) | Expr::CCharLiteral(_) => {}
        Expr::CGil(ast::ExprCGil { condition, .. }) => {
            if let Some(condition) = condition {
                visitor.visit_expr(condition);
            }
        }
        Expr::CForFromBounds(ast::ExprCForFromBounds { payload, .. }) => {
            visitor.visit_expr(&mut payload.bound1);
            visitor.visit_expr(&mut payload.bound2);
            if let Some(step) = &mut payload.step {
                visitor.visit_expr(step);
            }
        }
    }
}

pub fn walk_comprehension<V: Transformer + ?Sized>(visitor: &V, comprehension: &mut Comprehension) {
    visitor.visit_expr(&mut comprehension.iter);
    visitor.visit_expr(&mut comprehension.target);
    for expr in &mut comprehension.ifs {
        visitor.visit_expr(expr);
    }
}

pub fn walk_except_handler<V: Transformer + ?Sized>(
    visitor: &V,
    except_handler: &mut ExceptHandler,
) {
    if let Some(expr) = &mut except_handler.type_ {
        visitor.visit_expr(expr);
    }
    if let Some(target) = &mut except_handler.cython_target {
        visitor.visit_expr(target);
    }
    visitor.visit_body(&mut except_handler.body);
}

pub fn walk_arguments<V: Transformer + ?Sized>(visitor: &V, arguments: &mut Arguments) {
    // Note that there might be keywords before the last arg, e.g. in
    // f(*args, a=2, *args2, **kwargs)`, but we follow Python in evaluating first `args` and then
    // `keywords`. See also [Arguments::arguments_source_order`].
    for arg in &mut *arguments.args {
        visitor.visit_expr(arg);
    }
    for keyword in &mut *arguments.keywords {
        visitor.visit_keyword(keyword);
    }
}

pub fn walk_parameters<V: Transformer + ?Sized>(visitor: &V, parameters: &mut Parameters) {
    // Defaults are evaluated before annotations.
    for parameter in &mut parameters.items {
        if let Some(default) = &mut parameter.default {
            visitor.visit_expr(default);
        }
    }

    for parameter in &mut parameters.items {
        visitor.visit_parameter(parameter);
    }
}

pub fn walk_parameter<V: Transformer + ?Sized>(visitor: &V, parameter: &mut Parameter) {
    if let Some(cython) = &mut parameter.cython {
        if let Some(base_type) = &mut cython.base_type {
            visitor.visit_c_type(base_type);
        }
        if let Some(declarator) = &mut cython.declarator {
            visitor.visit_c_declarator(declarator);
        }
    }
    if let Some(expr) = &mut parameter.annotation {
        visitor.visit_annotation(expr);
    }
}

pub fn walk_keyword<V: Transformer + ?Sized>(visitor: &V, keyword: &mut Keyword) {
    visitor.visit_expr(&mut keyword.value);
}

pub fn walk_with_item<V: Transformer + ?Sized>(visitor: &V, with_item: &mut WithItem) {
    visitor.visit_expr(&mut with_item.context_expr);
    if let Some(expr) = &mut with_item.optional_vars {
        visitor.visit_expr(expr);
    }
}

pub fn walk_type_params<V: Transformer + ?Sized>(visitor: &V, type_params: &mut TypeParams) {
    for type_param in &mut type_params.type_params {
        visitor.visit_type_param(type_param);
    }
}

pub fn walk_type_param<V: Transformer + ?Sized>(visitor: &V, type_param: &mut TypeParam) {
    let TypeParam {
        range: _,
        node_index: _,
        kind: _,
        name: _,
        bound,
        default,
    } = type_param;
    if let Some(expr) = bound {
        visitor.visit_expr(expr);
    }
    if let Some(expr) = default {
        visitor.visit_expr(expr);
    }
}

pub fn walk_match_case<V: Transformer + ?Sized>(visitor: &V, match_case: &mut MatchCase) {
    visitor.visit_pattern(&mut match_case.pattern);
    if let Some(expr) = &mut match_case.guard {
        visitor.visit_expr(expr);
    }
    visitor.visit_body(&mut match_case.body);
}

pub fn walk_pattern<V: Transformer + ?Sized>(visitor: &V, pattern: &mut Pattern) {
    match pattern {
        Pattern::MatchValue(ast::PatternMatchValue { value, .. }) => {
            visitor.visit_expr(value);
        }
        Pattern::MatchSingleton(_) => {}
        Pattern::MatchSequence(ast::PatternMatchSequence { patterns, .. }) => {
            for pattern in patterns {
                visitor.visit_pattern(pattern);
            }
        }
        Pattern::MatchMapping(ast::PatternMatchMapping { items, .. }) => {
            // CPython evaluates all keys in a mapping pattern before matching any of its values.
            for item in items.iter_mut() {
                if let ast::MappingPatternItem::KeyPatternPair { key, .. } = item {
                    visitor.visit_expr(key);
                }
            }
            for item in items {
                if let ast::MappingPatternItem::KeyPatternPair { pattern, .. } = item {
                    visitor.visit_pattern(pattern);
                }
            }
        }
        Pattern::MatchClass(ast::PatternMatchClass { cls, arguments, .. }) => {
            visitor.visit_expr(cls);
            visitor.visit_pattern_arguments(arguments);
        }
        Pattern::MatchStar(_) => {}
        Pattern::MatchAs(ast::PatternMatchAs { pattern, .. }) => {
            if let Some(pattern) = pattern {
                visitor.visit_pattern(pattern);
            }
        }
        Pattern::MatchOr(ast::PatternMatchOr { patterns, .. }) => {
            for pattern in patterns {
                visitor.visit_pattern(pattern);
            }
        }
    }
}

pub fn walk_pattern_arguments<V: Transformer + ?Sized>(
    visitor: &V,
    pattern_arguments: &mut PatternArguments,
) {
    for item in &mut pattern_arguments.items {
        match item {
            ast::PatternOrKeyword::Pattern(pattern) => visitor.visit_pattern(pattern),
            ast::PatternOrKeyword::Keyword(keyword) => visitor.visit_pattern_keyword(keyword),
        }
    }
}

pub fn walk_pattern_keyword<V: Transformer + ?Sized>(
    visitor: &V,
    pattern_keyword: &mut PatternKeyword,
) {
    visitor.visit_pattern(&mut pattern_keyword.pattern);
}

pub fn walk_f_string<V: Transformer + ?Sized>(visitor: &V, f_string: &mut FString) {
    for element in &mut f_string.elements {
        visitor.visit_interpolated_string_element(element);
    }
}

pub fn walk_interpolated_string_element<V: Transformer + ?Sized>(
    visitor: &V,
    interpolated_string_element: &mut InterpolatedStringElement,
) {
    if let ast::InterpolatedStringElement::Interpolation(ast::InterpolatedElement {
        expression,
        format_spec,
        ..
    }) = interpolated_string_element
    {
        visitor.visit_expr(expression);
        if let Some(format_spec) = format_spec {
            for spec_element in &mut format_spec.elements {
                visitor.visit_interpolated_string_element(spec_element);
            }
        }
    }
}

pub fn walk_t_string<V: Transformer + ?Sized>(visitor: &V, t_string: &mut TString) {
    for element in &mut t_string.elements {
        visitor.visit_interpolated_string_element(element);
    }
}

pub fn walk_expr_context<V: Transformer + ?Sized>(_visitor: &V, _expr_context: &mut ExprContext) {}

pub fn walk_bool_op<V: Transformer + ?Sized>(_visitor: &V, _bool_op: &mut BoolOp) {}

pub fn walk_operator<V: Transformer + ?Sized>(_visitor: &V, _operator: &mut Operator) {}

pub fn walk_unary_op<V: Transformer + ?Sized>(_visitor: &V, _unary_op: &mut UnaryOp) {}

pub fn walk_cmp_op<V: Transformer + ?Sized>(_visitor: &V, _cmp_op: &mut CmpOp) {}

pub fn walk_alias<V: Transformer + ?Sized>(_visitor: &V, _alias: &mut Alias) {}

pub fn walk_string_literal<V: Transformer + ?Sized>(
    _visitor: &V,
    _string_literal: &mut StringLiteral,
) {
}

pub fn walk_bytes_literal<V: Transformer + ?Sized>(
    _visitor: &V,
    _bytes_literal: &mut BytesLiteral,
) {
}

/// Visits the expressions embedded in a C base type, such as the `N` of `cdef int buf[N]`.
pub fn walk_c_type<V: Transformer + ?Sized>(visitor: &V, c_type: &mut CType) {
    match c_type {
        CType::Name(_) => {}
        CType::Qualified(ast::CTypeQualified { base_type, .. })
        | CType::Nested(ast::CTypeNested { base_type, .. }) => visitor.visit_c_type(base_type),
        CType::Grouped(ast::CTypeGrouped {
            base_type,
            declarator,
            ..
        }) => {
            if let Some(base_type) = base_type {
                visitor.visit_c_type(base_type);
            }
            visitor.visit_c_declarator(declarator);
        }
        CType::Tuple(ast::CTypeTuple { components, .. }) => {
            for component in components {
                if let Some(base_type) = &mut component.base_type {
                    visitor.visit_c_type(base_type);
                }
                visitor.visit_c_declarator(&mut component.declarator);
            }
        }
        CType::Templated(ast::CTypeTemplated {
            base_type,
            arguments,
            keywords,
            ..
        }) => {
            visitor.visit_c_type(base_type);
            for argument in arguments {
                walk_c_type_argument(visitor, argument);
            }
            for keyword in keywords {
                walk_c_type_argument(visitor, &mut keyword.value);
            }
        }
        CType::MemoryView(ast::CTypeMemoryView {
            base_type, axes, ..
        }) => {
            visitor.visit_c_type(base_type);
            for axis in axes {
                visitor.visit_expr(axis);
            }
        }
    }
}

fn walk_c_type_argument<V: Transformer + ?Sized>(visitor: &V, argument: &mut CTypeArgument) {
    match argument {
        CTypeArgument::Type(type_id) => {
            if let Some(base_type) = &mut type_id.base_type {
                visitor.visit_c_type(base_type);
            }
            visitor.visit_c_declarator(&mut type_id.declarator);
        }
        CTypeArgument::Value(value) => visitor.visit_expr(value),
    }
}

/// Visits the expressions embedded in a C declarator: array dimensions, parameter defaults and
/// annotations, and the value of an exception specification.
pub fn walk_c_declarator<V: Transformer + ?Sized>(visitor: &V, c_declarator: &mut CDeclarator) {
    match c_declarator {
        CDeclarator::Name(ast::CDeclaratorName { default, .. }) => {
            if let Some(default) = default {
                visitor.visit_expr(default);
            }
        }
        CDeclarator::Operator(_) => {}
        CDeclarator::Pointer(ast::CDeclaratorPointer { base, .. })
        | CDeclarator::Qualified(ast::CDeclaratorQualified { base, .. })
        | CDeclarator::Reference(ast::CDeclaratorReference { base, .. }) => {
            visitor.visit_c_declarator(base);
        }
        CDeclarator::Array(ast::CDeclaratorArray {
            base, dimension, ..
        }) => {
            visitor.visit_c_declarator(base);
            if let Some(dimension) = dimension {
                visitor.visit_expr(dimension);
            }
        }
        CDeclarator::Function(ast::CDeclaratorFunction {
            base,
            parameters,
            exception,
            ..
        }) => {
            visitor.visit_c_declarator(base);
            for parameter in parameters {
                if let Some(base_type) = &mut parameter.base_type {
                    visitor.visit_c_type(base_type);
                }
                visitor.visit_c_declarator(&mut parameter.declarator);
                if let Some(annotation) = &mut parameter.annotation {
                    visitor.visit_annotation(annotation);
                }
                if let Some(default) = &mut parameter.default {
                    visitor.visit_expr(default);
                }
            }
            if let Some(exception) = exception
                && let CExceptionKind::Value { value, .. } = &mut exception.kind
            {
                visitor.visit_expr(value);
            }
        }
        CDeclarator::Grouped(ast::CDeclaratorGrouped { inner, .. }) => {
            visitor.visit_c_declarator(inner);
        }
    }
}
