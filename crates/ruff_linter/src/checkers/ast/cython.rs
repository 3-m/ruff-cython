//! Binding, scope and reference construction for the Cython-only AST nodes.
//!
//! Everything in this module is reachable only from a `.pyx`, `.pxd` or `.pxi` source: the Python
//! grammar never produces the statements, types or declarators it handles, so a Python or `.pyi`
//! file takes exactly the same path through [`Checker`] as Python itself.
//!
//! The behavior modeled here follows Cython's own compiler. The two files worth having open
//! alongside it are `Cython/Compiler/Symtab.py`, which defines the scope classes, and
//! `Cython/Compiler/Nodes.py`, whose `declare` and `analyse_declarations` methods decide which
//! scope each name lands in.
//!
//! Which Cython blocks are namespaces, and which are not:
//!
//! | Block | Cython scope class | Namespace? |
//! | --- | --- | --- |
//! | `cdef`/`cpdef` function body | `LocalScope` | yes |
//! | `cdef class C:` body | `CClassScope` | yes |
//! | `cdef struct S:` / `union` body | `StructOrUnionScope` | yes |
//! | `cdef cppclass K:` body | `CppClassScope` | yes |
//! | `property x:` body | `PropertyScope` | yes |
//! | `cdef enum class E:` body | `CppScopedEnumScope` | yes |
//! | `cdef enum E:` body | none | **no**: members leak, as in C |
//! | `cdef extern from "h":` body | none | **no** |
//! | `cdef:` block | none | **no** |
//! | `with gil`/`nogil`, `with template[T]:` | none | **no** |

use ruff_python_ast::helpers::collect_import_from_member;
use ruff_python_ast::identifier::Identifier as _;
use ruff_python_ast::name::QualifiedName;
use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{
    self as ast, CDeclarator, CEnumScope, CExceptionKind, CPlusHandler, CType, Expr, Stmt,
};
use ruff_python_semantic::{
    BindingFlags, BindingKind, FromImport, Globals, Import, ScopeKind, SemanticModel,
    SemanticModelFlags, SubmoduleImport,
};
use ruff_text_size::{Ranged, TextRange, TextSize};

use crate::checkers::ast::Checker;
use crate::docstrings;
use crate::docstrings::extraction::ExtractionTarget;

use super::{DocstringState, ExpectedDocstringKind, analyze};

fn find_exec_in(source: &str) -> Option<usize> {
    let bytes = source.as_bytes();
    let mut depth = 0u32;
    let mut offset = 0;
    while offset < bytes.len() {
        match bytes[offset] {
            b'\'' | b'"' => {
                let quote = bytes[offset];
                offset += 1;
                while offset < bytes.len() {
                    if bytes[offset] == b'\\' {
                        offset += 2;
                    } else if bytes[offset] == quote {
                        offset += 1;
                        break;
                    } else {
                        offset += 1;
                    }
                }
            }
            b'(' | b'[' | b'{' => {
                depth += 1;
                offset += 1;
            }
            b')' | b']' | b'}' => {
                depth = depth.saturating_sub(1);
                offset += 1;
            }
            b' ' if depth == 0 && source[offset..].starts_with(" in ") => return Some(offset + 1),
            _ => offset += 1,
        }
    }
    None
}

struct OpaqueExpressionVisitor<'a, 'db> {
    semantic: &'a mut SemanticModel<'db>,
    source: &'db str,
}

struct OpaqueBinderDetector {
    found: bool,
}

impl<'a> visitor::Visitor<'a> for OpaqueBinderDetector {
    fn visit_expr(&mut self, expr: &'a Expr) {
        if matches!(
            expr,
            Expr::Lambda(_)
                | Expr::ListComp(_)
                | Expr::SetComp(_)
                | Expr::DictComp(_)
                | Expr::Generator(_)
                | Expr::Named(_)
        ) {
            self.found = true;
        } else {
            visitor::walk_expr(self, expr);
        }
    }
}

impl<'a> visitor::Visitor<'a> for OpaqueExpressionVisitor<'_, '_> {
    fn visit_expr(&mut self, expr: &'a Expr) {
        if let Expr::Name(name) = expr
            && name.ctx.is_load()
        {
            self.semantic
                .resolve_cython_load(&self.source[name.range()], name.range());
        }
        visitor::walk_expr(self, expr);
    }
}

impl<'a> Checker<'a> {
    /// Bind, scope and resolve the names introduced or used by a Cython-only statement.
    ///
    /// Statements that neither bind nor scope anything (`include "x.pxi"` and `DEF`-guarded `IF`
    /// blocks) are not routed here and keep the default traversal.
    pub(super) fn visit_cython_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::CImport(c_import) => self.visit_c_import(c_import),
            Stmt::CImportFrom(c_import_from) => self.visit_c_import_from(c_import_from),
            Stmt::CDecl(c_decl) => self.visit_c_decl(c_decl),
            Stmt::CFunctionDef(c_function_def) => self.visit_c_function_def(c_function_def),
            // `cdef:` and `cdef extern from "h":` only supply shared modifiers to the declarations
            // they contain. `CDefExternNode.analyse_declarations` passes the enclosing `env`
            // straight through to its body, so neither block is a namespace.
            Stmt::CDefBlock(ast::StmtCDefBlock { body, .. })
            | Stmt::CExtern(ast::StmtCExtern { body, .. }) => self.visit_body(body),
            Stmt::CTypedef(c_typedef) => self.visit_c_typedef(c_typedef),
            Stmt::CStruct(c_struct) => self.visit_c_struct(c_struct),
            Stmt::CEnum(c_enum) => self.visit_c_enum(c_enum),
            Stmt::CFused(c_fused) => self.visit_c_fused(c_fused),
            Stmt::CppClass(cpp_class) => self.visit_cpp_class(cpp_class),
            Stmt::CClassDef(c_class_def) => self.visit_c_class_def(c_class_def),
            Stmt::CProperty(c_property) => self.visit_c_property(c_property),
            Stmt::CWithTemplate(c_with_template) => self.visit_c_with_template(c_with_template),
            Stmt::CompileTimeDef(compile_time_def) => {
                self.visit_compile_time_def(compile_time_def);
            }
            Stmt::CForFrom(c_for_from) => self.visit_c_for_from(c_for_from),
            Stmt::FunctionDef(_)
            | Stmt::ClassDef(_)
            | Stmt::Return(_)
            | Stmt::Delete(_)
            | Stmt::TypeAlias(_)
            | Stmt::Assign(_)
            | Stmt::AugAssign(_)
            | Stmt::AnnAssign(_)
            | Stmt::For(_)
            | Stmt::While(_)
            | Stmt::If(_)
            | Stmt::With(_)
            | Stmt::Match(_)
            | Stmt::Raise(_)
            | Stmt::Try(_)
            | Stmt::Assert(_)
            | Stmt::Import(_)
            | Stmt::ImportFrom(_)
            | Stmt::Global(_)
            | Stmt::Nonlocal(_)
            | Stmt::Expr(_)
            | Stmt::Pass(_)
            | Stmt::Break(_)
            | Stmt::Continue(_)
            | Stmt::IpyEscapeCommand(_)
            | Stmt::CInclude(_)
            | Stmt::CompileTimeIf(_) => visitor::walk_stmt(self, stmt),
            // Python 2 syntax kept as source text. An opaque `def f((a, b)):` hides both the
            // function's binding and its parameter bindings, but the simple statement forms bind
            // nothing and can have their loads recovered from the source text.
            Stmt::COpaque(opaque) => {
                if opaque.is_simple_statement() {
                    self.visit_simple_opaque_cython_statement(opaque);
                } else {
                    self.semantic.flag_opaque_cython_statement(true);
                }
                visitor::walk_stmt(self, stmt);
            }
        }
    }

    /// Recover the loads in a Python 2 statement that the parser has to retain as opaque text.
    ///
    /// The simple forms (`print`, `exec` and old-style `raise`) do not bind names. Parse their
    /// operands as ordinary Python expressions so f-string replacements, attributes, subscripts,
    /// and other expression forms follow the normal load rules.
    #[expect(clippy::cast_possible_truncation)]
    fn visit_simple_opaque_cython_statement(&mut self, stmt: &'a ast::StmtCOpaque) {
        let source = self.locator().contents();
        let range = stmt.range;
        let text = &source[range];
        let Some((keyword, keyword_len)) = ["print", "exec", "raise"].iter().find_map(|keyword| {
            text.strip_prefix(keyword)
                .map(|_| (*keyword, keyword.len()))
        }) else {
            self.semantic.flag_opaque_cython_statement(false);
            return;
        };
        let operand_start = range.start() + TextSize::from(keyword_len as u32);
        let operands = TextRange::new(operand_start, range.end());

        let parsed = match keyword {
            "exec" => self.parse_exec_operands(source, operands),
            "print" if source[operands].trim_start().starts_with(">>") => {
                let redirect = operands.start()
                    + TextSize::from(
                        (source[operands].len() - source[operands].trim_start().len() + 2) as u32,
                    );
                self.visit_opaque_expression(source, TextRange::new(redirect, operands.end()))
            }
            _ => self.visit_opaque_expression(source, operands),
        };
        if !parsed {
            self.semantic.flag_opaque_cython_statement(false);
        }
    }

    #[expect(clippy::cast_possible_truncation)]
    fn parse_exec_operands(&mut self, source: &'a str, operands: TextRange) -> bool {
        let Some(in_offset) = find_exec_in(&source[operands]) else {
            return self.visit_opaque_expression(source, operands);
        };
        let in_start = operands.start() + TextSize::from(in_offset as u32);
        self.visit_opaque_expression(source, TextRange::new(operands.start(), in_start))
            && self.visit_opaque_expression(
                source,
                TextRange::new(in_start + TextSize::from(3), operands.end()),
            )
    }

    #[expect(clippy::cast_possible_truncation)]
    fn visit_opaque_expression(&mut self, source: &'a str, range: TextRange) -> bool {
        let range = TextRange::new(
            range.start()
                + TextSize::from((source[range].len() - source[range].trim_start().len()) as u32),
            range.end()
                - TextSize::from((source[range].len() - source[range].trim_end().len()) as u32),
        );
        if range.is_empty() {
            return true;
        }
        let Ok(parsed) = ruff_python_parser::parse_expression_range(source, range) else {
            return false;
        };
        let mut binder_detector = OpaqueBinderDetector { found: false };
        binder_detector.visit_expr(&parsed.syntax().body);
        if binder_detector.found {
            return false;
        }
        let mut visitor = OpaqueExpressionVisitor {
            semantic: &mut self.semantic,
            source,
        };
        visitor.visit_expr(&parsed.syntax().body);
        true
    }

    /// `cimport numpy as np`, `cimport libc.math`.
    ///
    /// A `cimport` binds the same shapes of name as an `import` does, so it reuses the import
    /// binding kinds and is only distinguished by [`BindingFlags::CIMPORT`]. It is not handed to
    /// the [`Importer`](crate::importer::Importer): the importer exists to build fixes that insert
    /// or rewrite Python `import` statements, and a `cimport` is not interchangeable with one.
    fn visit_c_import(&mut self, c_import: &'a ast::StmtCImport) {
        for alias in &c_import.names {
            let Some(module) = alias.name.split('.').next() else {
                continue;
            };
            self.semantic.add_module(module);

            let mut flags = BindingFlags::EXTERNAL | BindingFlags::CIMPORT;

            if alias.asname.is_none() && alias.name.contains('.') {
                let qualified_name = QualifiedName::user_defined(&alias.name);
                self.add_binding(
                    module,
                    alias.identifier(),
                    BindingKind::SubmoduleImport(SubmoduleImport {
                        qualified_name: Box::new(qualified_name),
                    }),
                    flags,
                );
            } else {
                if alias.asname.is_some() {
                    flags |= BindingFlags::ALIAS;
                }
                if alias
                    .asname
                    .as_ref()
                    .is_some_and(|asname| asname.as_str() == alias.name.as_str())
                {
                    flags |= BindingFlags::EXPLICIT_EXPORT;
                }

                let name = alias.asname.as_ref().unwrap_or(&alias.name);
                let qualified_name = QualifiedName::user_defined(&alias.name);
                self.add_binding(
                    name,
                    alias.identifier(),
                    BindingKind::Import(Import {
                        qualified_name: Box::new(qualified_name),
                    }),
                    flags,
                );
            }
        }
    }

    /// `from libcpp.vector cimport vector`, `from .types cimport *`.
    fn visit_c_import_from(&mut self, c_import_from: &'a ast::StmtCImportFrom) {
        let ast::StmtCImportFrom {
            module,
            names,
            level,
            ..
        } = c_import_from;
        let module = module.as_deref();

        if let Some(module) = module {
            self.semantic.add_module(module);
        }

        for alias in names {
            if alias.name.as_str() == "*" {
                self.semantic.current_scope_mut().add_star_import(
                    ruff_python_semantic::StarImport {
                        level: *level,
                        module,
                        is_cython: true,
                    },
                );
                continue;
            }

            let mut flags = BindingFlags::EXTERNAL | BindingFlags::CIMPORT;
            if alias.asname.is_some() {
                flags |= BindingFlags::ALIAS;
            }
            if alias
                .asname
                .as_ref()
                .is_some_and(|asname| asname.as_str() == alias.name.as_str())
            {
                flags |= BindingFlags::EXPLICIT_EXPORT;
            }

            let name = alias.asname.as_ref().unwrap_or(&alias.name);
            let qualified_name = collect_import_from_member(*level, module, &alias.name);
            self.add_binding(
                name,
                alias.identifier(),
                BindingKind::FromImport(FromImport {
                    qualified_name: Box::new(qualified_name),
                }),
                flags,
            );
        }
    }

    /// `cdef unsigned long *a, b[10] = init`.
    ///
    /// One statement introduces one name per declarator, all sharing the base type. The base type
    /// and each declarator are visited first so that an initializer such as the `x` of
    /// `cdef int x = x` still refers to the outer binding.
    ///
    /// A C++ function template declares its parameters in the same statement, and they are in
    /// scope for the return type as well as for the signature:
    ///
    /// ```cython
    /// cdef extern from "<iterator>" namespace "std":
    ///     back_insert_iterator[CONTAINER] back_inserter[CONTAINER](CONTAINER &)
    /// ```
    ///
    /// So the template scope, when there is one, wraps the whole declaration.
    fn visit_c_decl(&mut self, c_decl: &'a ast::StmtCDecl) {
        let payload = &c_decl.payload;
        for decorator in &payload.decorator_list {
            self.visit_decorator(decorator);
        }

        let templates: Vec<&ast::ExprName> = payload
            .declarators
            .iter()
            .flat_map(CDeclarator::template_parameters)
            .collect();
        let has_templates = !templates.is_empty();

        if has_templates {
            self.push_c_template_scope(&templates);
        }

        if let Some(base_type) = &payload.base_type {
            self.visit_c_type(base_type);
        }
        for declarator in &payload.declarators {
            self.visit_c_declarator(declarator);
        }

        if has_templates {
            self.analyze.scopes.push(self.semantic.scope_id);
            self.semantic.pop_scope();
        }

        // The declared names themselves belong to the enclosing scope, not to the template
        // scope: `back_inserter` is callable from anywhere the `cdef extern` block is.
        for declarator in &payload.declarators {
            if let Some(name) = declarator.name() {
                self.add_binding(
                    name.as_str(),
                    name.range(),
                    BindingKind::CDeclaration,
                    BindingFlags::empty(),
                );
            }
        }
    }

    /// Open a scope holding the parameters of a C++ function template.
    ///
    /// Cython analyzes such a signature in a throwaway `TemplateScope`
    /// (`CFuncDeclaratorNode.analyse` in `Cython/Compiler/Nodes.py`), so the parameters are
    /// visible to the declaration and to nothing else. [`ScopeKind::Type`] is Ruff's existing
    /// scope for exactly that shape (a scope that holds type parameters, wraps a signature and
    /// is otherwise transparent to name resolution), so it is reused rather than duplicated.
    fn push_c_template_scope(&mut self, templates: &[&'a ast::ExprName]) {
        self.semantic.push_scope(ScopeKind::Type);
        for template in templates {
            self.add_binding(
                template.id.as_str(),
                template.range(),
                BindingKind::TypeParam,
                BindingFlags::empty(),
            );
        }
    }

    /// `cdef int add(int a, int b) except? -1:`.
    ///
    /// The signature is resolved in the enclosing scope and the body is deferred, exactly as for a
    /// `def` function, so that two `cdef` functions may call each other regardless of order.
    /// Parameters are bound in the deferred pass, in the function's own scope.
    fn visit_c_function_def(&mut self, c_function_def: &'a ast::StmtCFunctionDef) {
        let payload = &c_function_def.payload;
        for decorator in &payload.decorator_list {
            self.visit_decorator(decorator);
        }
        if let Some(return_type) = &payload.return_type {
            self.visit_c_type(return_type);
        }
        self.visit_c_definition_declarator(&payload.declarator);

        if !self.semantic.current_scope().kind.is_method_container()
            && self.is_rule_enabled(crate::registry::Rule::BuiltinVariableShadowing)
            && let Some(name) = payload.declarator.name()
        {
            crate::rules::flake8_builtins::rules::builtin_variable_shadowing(
                self,
                name.as_str(),
                name.range(),
            );
        }

        let definition = docstrings::extraction::extract_definition(
            ExtractionTarget::CFunction(c_function_def),
            self.semantic.definition_id,
            &self.semantic.definitions,
        );
        self.semantic.push_definition(definition);
        self.semantic
            .push_scope(ScopeKind::CFunction(c_function_def));
        self.semantic.flags -= SemanticModelFlags::EXCEPTION_HANDLER;
        self.visit.functions.push(self.semantic.snapshot());

        if let Some(globals) = Globals::from_body(&c_function_def.body) {
            self.semantic.set_globals(globals);
        }
        let scope_id = self.semantic.scope_id;
        self.analyze.scopes.push(scope_id);
        self.semantic.pop_scope();
        self.semantic.pop_definition();

        if let Some(name) = payload.declarator.name() {
            self.add_binding(
                name.as_str(),
                name.range(),
                BindingKind::CFunctionDefinition(scope_id),
                BindingFlags::empty(),
            );
        }
    }

    /// Bind a `cdef` function's parameters and visit its body, with the function's own scope
    /// restored.
    ///
    /// A C parameter may be nameless (`cdef void g(int*)` is a complete declaration), in which
    /// case there is nothing to bind. A parameter written as a bare name is nameless too as far
    /// as the parse tree is concerned, because the name landed in the base type; see
    /// [`ast::CParameter::implicit_name`]. In a definition that name is the parameter's name, so it
    /// is bound here just like an explicitly named one.
    pub(super) fn visit_deferred_c_function(&mut self, c_function_def: &'a ast::StmtCFunctionDef) {
        if let Some(parameters) = c_function_def.payload.declarator.parameters() {
            for parameter in parameters {
                let name = parameter.name();
                if let Some(name) = name {
                    self.add_binding(
                        name.as_str(),
                        name.range(),
                        BindingKind::Argument,
                        BindingFlags::empty(),
                    );
                }
            }
            analyze::c_parameters(parameters, self);
        }
        // A body's first statement consumes this state. A declaration without a body (as in a
        // `.pxd`) must not leave it set, or the next statement elsewhere would be taken for a
        // docstring.
        if !c_function_def.body.is_empty() {
            self.docstring_state = DocstringState::Expected(ExpectedDocstringKind::Function);
        }
        self.visit_body(&c_function_def.body);
    }

    /// `ctypedef unsigned long ulong_t`, `ctypedef int (*callback)(void *)`.
    fn visit_c_typedef(&mut self, c_typedef: &'a ast::StmtCTypedef) {
        self.visit_c_type(&c_typedef.base_type);
        for declarator in &c_typedef.declarators {
            self.visit_c_declarator(declarator);
            if let Some(name) = declarator.name() {
                self.add_binding(
                    name.as_str(),
                    name.range(),
                    BindingKind::CTypeDefinition,
                    BindingFlags::empty(),
                );
            }
        }
    }

    /// `cdef struct Node: Node *next`.
    ///
    /// `StructOrUnionScope` is built without an outer scope, so a member never leaks into the
    /// enclosing namespace and never shadows anything there. The struct's own name is bound before
    /// its body is visited, because Cython declares the aggregate first and so a self-referential
    /// member resolves.
    fn visit_c_struct(&mut self, c_struct: &'a ast::StmtCStruct) {
        let name = &c_struct.payload.name;
        self.add_binding(
            name.as_str(),
            name.range(),
            BindingKind::CTypeDefinition,
            BindingFlags::empty(),
        );

        self.semantic.push_scope(ScopeKind::CStruct(c_struct));
        self.semantic.flags -= SemanticModelFlags::EXCEPTION_HANDLER;
        self.visit_body(&c_struct.body);
        self.analyze.scopes.push(self.semantic.scope_id);
        self.semantic.pop_scope();
    }

    /// `cdef enum Flavour: SWEET, SOUR` and `cpdef enum class Flavour(int): SWEET`.
    ///
    /// `CEnumDefNode.analyse_declarations` declares the members of an unscoped enum into the
    /// enclosing `env`, matching C, where `enum { SWEET }` makes `SWEET` visible to its
    /// surroundings. Only the C++ spellings `enum class` and `enum struct` get a scope of their
    /// own, `CppScopedEnumScope`.
    fn visit_c_enum(&mut self, c_enum: &'a ast::StmtCEnum) {
        let payload = &c_enum.payload;
        if let Some(underlying_type) = &payload.underlying_type {
            self.visit_c_type(underlying_type);
        }
        if let Some(name) = &payload.name {
            self.add_binding(
                name.as_str(),
                name.range(),
                BindingKind::CTypeDefinition,
                BindingFlags::empty(),
            );
        }

        match payload.scoped_kind {
            CEnumScope::Unscoped => {
                for item in &payload.items {
                    self.visit_c_enum_item(item);
                }
            }
            CEnumScope::Class | CEnumScope::Struct => {
                self.semantic.push_scope(ScopeKind::CScopedEnum(c_enum));
                for item in &payload.items {
                    self.visit_c_enum_item(item);
                }
                self.analyze.scopes.push(self.semantic.scope_id);
                self.semantic.pop_scope();
            }
        }
    }

    /// One `NAME = value` entry of an enum body. The value is visited first so that
    /// `cdef enum: A = 1, B = A + 1` resolves `A`.
    fn visit_c_enum_item(&mut self, item: &'a ast::CEnumItem) {
        if let Some(value) = &item.value {
            self.visit_expr(value);
        }
        self.add_binding(
            item.name.as_str(),
            item.name.range(),
            BindingKind::CEnumMember,
            BindingFlags::empty(),
        );
    }

    /// `ctypedef fused number: int, double`.
    fn visit_c_fused(&mut self, c_fused: &'a ast::StmtCFused) {
        for type_id in &c_fused.types {
            self.visit_c_type_id(type_id);
        }
        self.add_binding(
            c_fused.name.as_str(),
            c_fused.name.range(),
            BindingKind::CTypeDefinition,
            BindingFlags::empty(),
        );
    }

    /// `cdef cppclass Stack[T](Base[T]):`.
    ///
    /// The template parameters live in the class's own `CppClassScope`, and the base classes may
    /// use them, so the bases are resolved inside that scope rather than outside it.
    fn visit_cpp_class(&mut self, cpp_class: &'a ast::StmtCppClass) {
        let payload = &cpp_class.payload;
        self.add_binding(
            payload.name.as_str(),
            payload.name.range(),
            BindingKind::CTypeDefinition,
            BindingFlags::empty(),
        );

        self.semantic.push_scope(ScopeKind::CppClass(cpp_class));
        self.semantic.flags -= SemanticModelFlags::EXCEPTION_HANDLER;
        if let Some(templates) = &payload.templates {
            for template in templates {
                self.add_binding(
                    template.name.as_str(),
                    template.name.range(),
                    BindingKind::TypeParam,
                    BindingFlags::empty(),
                );
            }
        }
        // C++'s implicit `this` pointer, which a method body may use:
        //
        // ```cython
        // cdef cppclass Foo:
        //     int get_foo():
        //         return this._foo
        // ```
        //
        // `Scope.declare_cpp_class` in `Cython/Compiler/Symtab.py` declares `this` as a variable
        // of the class's own scope, so it is bound once here rather than per method. It is
        // written nowhere in the source, so it takes the class name's range.
        self.add_binding(
            "this",
            payload.name.range(),
            BindingKind::CDeclaration,
            BindingFlags::empty(),
        );
        for base in &payload.bases {
            self.visit_c_type_id(base);
        }
        self.visit_body(&cpp_class.body);
        self.analyze.scopes.push(self.semantic.scope_id);
        self.semantic.pop_scope();
    }

    /// `cdef class Node(Base):`.
    ///
    /// Unlike a Python `class`, the name is bound before the body is visited. Cython declares an
    /// extension type in a separate earlier pass (`CClassDefNode.declare` runs before any
    /// `analyse_declarations`), which is what makes the common self-referential member work:
    ///
    /// ```cython
    /// cdef class Node:
    ///     cdef Node next
    /// ```
    ///
    /// The bases are resolved in the enclosing scope, as `CClassDefNode.analyse_declarations`
    /// does. The bracketed options (`[object PyFooObject, type PyFoo_Type]`) name C identifiers
    /// that are emitted verbatim into the generated C, not Python names, so they are not
    /// references.
    ///
    /// A dotted name such as `ctypedef class numpy.ndarray [object PyArrayObject]:` is bound
    /// locally under its last component. Cython would place a non-`extern` one in the cimported
    /// module's scope instead, but resolving that needs the companion `.pxd`, which this crate
    /// does not load; binding locally is the choice that cannot invent an undefined name.
    fn visit_c_class_def(&mut self, c_class_def: &'a ast::StmtCClassDef) {
        let payload = &c_class_def.payload;
        for decorator in &payload.decorator_list {
            self.visit_decorator(decorator);
        }
        for base in &payload.bases {
            self.visit_c_type_id(base);
        }

        let name = payload.as_name.as_ref().unwrap_or(&payload.name);
        let scope_id = self.semantic.next_scope_id();
        self.add_binding(
            name.as_str(),
            name.range(),
            BindingKind::CClassDefinition(scope_id),
            BindingFlags::empty(),
        );

        let definition = docstrings::extraction::extract_definition(
            ExtractionTarget::CClass(c_class_def),
            self.semantic.definition_id,
            &self.semantic.definitions,
        );
        self.semantic.push_definition(definition);
        self.semantic.push_scope(ScopeKind::CClass(c_class_def));
        debug_assert_eq!(self.semantic.scope_id, scope_id);
        self.semantic.flags -= SemanticModelFlags::EXCEPTION_HANDLER;
        // As for a C function, a forward declaration (`cdef class C`) has no body to consume this
        // state.
        if !c_class_def.body.is_empty() {
            self.docstring_state = DocstringState::Expected(ExpectedDocstringKind::Class);
        }
        self.visit_body(&c_class_def.body);
        self.analyze.scopes.push(self.semantic.scope_id);
        self.semantic.pop_scope();
        self.semantic.pop_definition();
    }

    /// The legacy `property x:` block inside a `cdef class` body.
    ///
    /// `declare_property` puts the property's name in the enclosing class scope and gives its body
    /// a `PropertyScope`, so the `__get__` and `__set__` it contains do not become class
    /// attributes.
    fn visit_c_property(&mut self, c_property: &'a ast::StmtCProperty) {
        self.add_binding(
            c_property.name.as_str(),
            c_property.name.range(),
            BindingKind::CDeclaration,
            BindingFlags::empty(),
        );

        self.semantic.push_scope(ScopeKind::CProperty(c_property));
        self.visit_body(&c_property.body);
        self.analyze.scopes.push(self.semantic.scope_id);
        self.semantic.pop_scope();
    }

    /// Cython ignores the names in a `with template[...]` wrapper. Only the declaration in its
    /// body contributes bindings to the enclosing scope.
    fn visit_c_with_template(&mut self, c_with_template: &'a ast::StmtCWithTemplate) {
        self.visit_body(&c_with_template.body);
    }

    /// Returns `true` if `name` is one of the predefined names of Cython's compile-time
    /// environment and the reference to it is evaluated at compile time.
    ///
    /// `initial_compile_time_env` in `Cython/Compiler/Scanning.py` declares the `UNAME_*` values,
    /// but Cython only substitutes them in `IF`/`ELIF` conditions and `DEF` values. In any other
    /// expression, `UNAME_SYSNAME` is an undeclared name, so this is not a builtin of the whole
    /// file.
    pub(super) fn is_cython_predefined_compile_time_name(&self, name: &str) -> bool {
        self.source_type.is_cython()
            && matches!(
                name,
                "UNAME_SYSNAME"
                    | "UNAME_NODENAME"
                    | "UNAME_RELEASE"
                    | "UNAME_VERSION"
                    | "UNAME_MACHINE"
            )
            // The statements nested in an `IF` body are statements of their own, so the current
            // statement is the `IF` or `DEF` only while one of its expressions is being visited.
            && matches!(
                self.semantic.current_statement(),
                Stmt::CompileTimeIf(_) | Stmt::CompileTimeDef(_)
            )
    }

    /// `cython.declare(x=cython.int, y=cython.double)`, Cython's pure-Python-mode declaration of
    /// several names at once.
    ///
    /// Like `cdef int x, y`, it declares each keyword name in the enclosing scope. Cython only
    /// accepts this form as a statement, so `a = cython.declare(x=cython.int)` declares nothing.
    /// The positional form, `x = cython.declare(cython.int)`, is an ordinary assignment.
    pub(super) fn bind_cython_declare_keywords(
        &mut self,
        call: &'a Expr,
        func: &'a Expr,
        arguments: &'a ast::Arguments,
    ) {
        if !self.source_type.is_cython()
            || arguments.keywords.is_empty()
            || !matches!(
                self.semantic.current_statement(),
                Stmt::Expr(ast::StmtExpr { value, .. }) if value.range() == call.range()
            )
            || !self
                .semantic
                .resolve_qualified_name(func)
                .is_some_and(|qualified_name| {
                    matches!(qualified_name.segments(), ["cython", "declare"])
                })
        {
            return;
        }

        for keyword in &arguments.keywords {
            if let Some(name) = &keyword.arg {
                self.add_binding(
                    name.as_str(),
                    name.range(),
                    BindingKind::CDeclaration,
                    BindingFlags::empty(),
                );
            }
        }
    }

    /// `DEF MAX_SIZE = 1024`, Cython's compile-time constant.
    fn visit_compile_time_def(&mut self, compile_time_def: &'a ast::StmtCompileTimeDef) {
        self.visit_expr(&compile_time_def.value);
        self.add_binding(
            compile_time_def.name.as_str(),
            compile_time_def.name.range(),
            BindingKind::CCompileTimeConstant,
            BindingFlags::empty(),
        );
    }

    /// `for i from 0 <= i < n by 2:`.
    ///
    /// The target is the same kind of loop variable as a Python `for` target. The bounds are
    /// visited first because they are evaluated before the loop variable exists.
    fn visit_c_for_from(&mut self, c_for_from: &'a ast::StmtCForFrom) {
        let payload = &c_for_from.payload;
        self.visit_expr(&payload.bound1);
        self.visit_expr(&payload.bound2);
        if let Some(step) = &payload.step {
            self.visit_expr(step);
        }
        if let Expr::Name(name) = &payload.target {
            self.add_binding(
                name.id.as_str(),
                name.range(),
                BindingKind::LoopVar,
                BindingFlags::empty(),
            );
        } else {
            self.visit_expr(&payload.target);
        }
        self.visit_body(&c_for_from.body);
        self.visit_body(&c_for_from.orelse);
    }

    /// See [`Checker::visit_c_type`](ruff_python_ast::visitor::Visitor::visit_c_type).
    pub(super) fn visit_cython_c_type(&mut self, c_type: &'a CType) {
        if let CType::Name(type_name) = c_type {
            // `cdef np.ndarray arr` uses `np`, and `ndarray` is looked up on it rather than in any
            // scope. A plain name is resolved even when it is one of the C type names Cython
            // provides without a declaration, because those names may also be written as a
            // `cimport`: `from libc.stddef cimport size_t` binds `size_t`, and `cdef size_t n`
            // has to count as a use of that binding. When there is no such binding the name
            // resolves to a Cython builtin instead, so this reports no undefined name.
            if let Some(first) = type_name.path.first() {
                self.resolve_cython_name(first);
            } else if let Some(name) = &type_name.name {
                self.resolve_cython_name(name);
            }
        }
        visitor::walk_c_type(self, c_type);
    }

    /// See [`Checker::visit_c_declarator`](ruff_python_ast::visitor::Visitor::visit_c_declarator).
    ///
    /// Every declarator that reaches this method is a *declaration*: the one declarator in the
    /// program that belongs to a function definition is visited by
    /// [`Self::visit_c_definition_declarator`] instead.
    pub(super) fn visit_cython_c_declarator(&mut self, c_declarator: &'a CDeclarator) {
        if let CDeclarator::Function(function) = c_declarator {
            // The brackets of a C++ function template declare their contents, so visit the name
            // underneath them rather than the brackets themselves. The scope that holds them is
            // opened by the enclosing statement, which needs it for the return type too.
            if c_declarator.function_template_parameters().is_some()
                && let CDeclarator::Array(array) = function.base.as_ref()
            {
                self.visit_c_declarator(&array.base);
            } else {
                self.visit_c_declarator(&function.base);
            }
            for parameter in &function.parameters {
                self.visit_c_parameter(parameter, CParameterContext::Declaration);
            }
            self.visit_c_exception_spec(function.exception.as_deref());
            return;
        }
        visitor::walk_c_declarator(self, c_declarator);
    }

    /// Visit the declarator of a `cdef` function *definition*.
    ///
    /// This differs from [`Self::visit_cython_c_declarator`] in one place: the parameters of the
    /// function being defined are read with [`CParameterContext::Definition`]. Only the outermost
    /// function declarator is the definition's own; a parameter that is itself a function
    /// pointer, as in `cdef int apply(int (*op)(a, b)):`, declares rather than defines `op`, so
    /// its own parameters go back through the declaration path.
    fn visit_c_definition_declarator(&mut self, declarator: &'a CDeclarator) {
        match declarator {
            CDeclarator::Function(function) => {
                self.visit_c_declarator(&function.base);
                for parameter in &function.parameters {
                    self.visit_c_parameter(parameter, CParameterContext::Definition);
                }
                self.visit_c_exception_spec(function.exception.as_deref());
            }
            CDeclarator::Pointer(ast::CDeclaratorPointer { base, .. })
            | CDeclarator::Qualified(ast::CDeclaratorQualified { base, .. })
            | CDeclarator::Reference(ast::CDeclaratorReference { base, .. }) => {
                self.visit_c_definition_declarator(base);
            }
            CDeclarator::Array(ast::CDeclaratorArray {
                base, dimension, ..
            }) => {
                self.visit_c_definition_declarator(base);
                if let Some(dimension) = dimension {
                    self.visit_expr(dimension);
                }
            }
            CDeclarator::Grouped(ast::CDeclaratorGrouped { inner, .. }) => {
                self.visit_c_definition_declarator(inner);
            }
            CDeclarator::Name(_) | CDeclarator::Operator(_) => {
                self.visit_c_declarator(declarator);
            }
        }
    }

    /// Visit one parameter of a C signature.
    ///
    /// The parameter's name is bound elsewhere (only a definition has a scope to bind it in),
    /// so all this does is decide whether the base type is a use of a type name.
    fn visit_c_parameter(&mut self, parameter: &'a ast::CParameter, context: CParameterContext) {
        if let Some(base_type) = &parameter.base_type {
            match parameter.implicit_name() {
                None => self.visit_c_type(base_type),
                // In a definition the bare name is unconditionally the parameter's own name, so
                // it names nothing in any scope and must not be looked up.
                Some(_) if context == CParameterContext::Definition => {}
                // In a declaration it is a type if a type of that name is in scope, and the
                // parameter's name otherwise. Resolving it marks the type as used; failing to
                // resolve it is not an error, because that is the case where Cython reads it as
                // the parameter's name.
                Some(name) => {
                    if self.semantic.lookup_symbol(name.as_str()).is_bound() {
                        self.visit_c_type(base_type);
                    }
                }
            }
        }
        self.visit_c_declarator(&parameter.declarator);
        if let Some(annotation) = &parameter.annotation {
            self.visit_annotation(annotation);
        }
        if let Some(default) = &parameter.default {
            self.visit_expr(default);
        }
    }

    /// Visit the exception specification of a function declarator as a use of the names it
    /// mentions.
    ///
    /// `cdef void f() except +MyError` calls `MyError()` to raise, so the handler names a
    /// binding. `except? -1` and friends carry an ordinary expression instead.
    fn visit_c_exception_spec(&mut self, exception: Option<&'a ast::CExceptionSpec>) {
        let Some(exception) = exception else {
            return;
        };
        match &exception.kind {
            CExceptionKind::Value { value, .. } => {
                let was_in_exception_value = self.in_cython_exception_value;
                self.in_cython_exception_value = true;
                self.visit_expr(value);
                self.in_cython_exception_value = was_in_exception_value;
            }
            CExceptionKind::Plus {
                handler: Some(CPlusHandler::Name(name)),
            } => self.resolve_cython_name(name),
            CExceptionKind::NoExcept
            | CExceptionKind::Star
            | CExceptionKind::Plus {
                handler: None | Some(CPlusHandler::Star),
            } => {}
        }
    }

    /// Visit a type-id (a base type plus its abstract declarator) as a use of names.
    fn visit_c_type_id(&mut self, type_id: &'a ast::CTypeId) {
        if let Some(base_type) = &type_id.base_type {
            self.visit_c_type(base_type);
        }
        self.visit_c_declarator(&type_id.declarator);
    }

    /// Record a read of `name`, which is a bare [`ast::Identifier`] rather than an
    /// [`Expr::Name`], against whatever binding it resolves to.
    ///
    /// Unresolved names are collected by the semantic model itself, so there is nothing to do with
    /// the result here.
    fn resolve_cython_name(&mut self, name: &'a ast::Identifier) {
        self.semantic
            .resolve_cython_load(name.as_str(), name.range());
    }
}

/// Whether a parameter list belongs to a function definition or to a bare declaration.
///
/// The same syntax means different things in the two: see [`c_parameter_implicit_name`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum CParameterContext {
    /// A `cdef` function written with a body, which Cython calls a `CFuncDefNode`.
    Definition,
    /// Everything else that has a parameter list: a `cdef extern` prototype, a method declared in
    /// a `.pxd`, a `cppclass` method, a `ctypedef`'d function pointer and a function-pointer
    /// parameter.
    Declaration,
}

#[cfg(test)]
mod tests {
    use std::fmt::Debug;
    use std::path::Path;

    use ruff_python_ast::visitor::Visitor;
    use ruff_python_ast::{ModModule, PySourceType, PythonVersion};
    use ruff_python_codegen::Stylist;
    use ruff_python_index::Indexer;
    use ruff_python_parser::{ParseOptions, Parsed, parse_unchecked};
    use ruff_python_semantic::{Module, ModuleKind, ModuleSource};

    use crate::Locator;
    use crate::checkers::ast::{Checker, LintContext};
    use crate::noqa::NoqaMapping;
    use crate::registry::Rule;
    use crate::settings::{LinterSettings, TargetVersion, flags};

    /// One binding of one scope, flattened into owned data so that assertions do not have to
    /// outlive the arenas a [`Checker`] borrows from.
    #[derive(Debug, PartialEq, Eq)]
    struct BindingSummary {
        name: String,
        kind: String,
        used: bool,
        companion_reference: bool,
    }

    #[derive(Debug)]
    struct ScopeSummary {
        kind: String,
        bindings: Vec<BindingSummary>,
    }

    #[derive(Debug)]
    struct ModelSummary {
        scopes: Vec<ScopeSummary>,
        unresolved: Vec<String>,
        /// Whether a companion file could not be read, which suppresses F821 for the source.
        companions_unresolved: bool,
        /// Whether some declaration may be missing from the model, which suppresses F821.
        declarations_may_be_incomplete: bool,
        /// Whether some reference may be missing from the model, which suppresses the rules
        /// that report unused names.
        references_may_be_incomplete: bool,
    }

    impl ModelSummary {
        fn global(&self) -> &ScopeSummary {
            &self.scopes[0]
        }

        /// The single scope whose kind has the given name, if there is exactly one.
        fn only_scope(&self, kind: &str) -> &ScopeSummary {
            let mut matching = self.scopes.iter().filter(|scope| scope.kind == kind);
            let Some(scope) = matching.next() else {
                panic!("no {kind} scope in {self:#?}");
            };
            assert!(matching.next().is_none(), "more than one {kind} scope");
            scope
        }
    }

    impl ScopeSummary {
        fn binding(&self, name: &str) -> &BindingSummary {
            let Some(binding) = self.bindings.iter().find(|binding| binding.name == name) else {
                panic!("no binding named `{name}` in {self:#?}");
            };
            binding
        }

        /// The names bound in this scope, excluding builtins.
        ///
        /// Ruff materializes a `Builtin` binding in the global scope the first time a name that
        /// happens to be a Python builtin is bound anywhere, so a declaration such as
        /// `cdef Node next` leaves a stray `next` builtin behind. That is pre-existing behavior
        /// shared with Python sources and is not what these tests are about.
        fn names(&self) -> Vec<&str> {
            let mut names: Vec<_> = self
                .bindings
                .iter()
                .filter(|binding| binding.kind != "Builtin")
                .map(|binding| binding.name.as_str())
                .collect();
            names.sort_unstable();
            names
        }
    }

    /// The name of an enum variant, which is everything a `Debug` rendering prints before the
    /// variant's payload.
    fn variant_name(value: &impl Debug) -> String {
        format!("{value:?}")
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect()
    }

    /// Run a Cython source through the [`Checker`] and summarize the semantic model it builds.
    ///
    /// No lint rules are enabled, because the Cython rule gate means none of them run on a Cython
    /// source yet; the point of these tests is the model, not the diagnostics.
    fn model(source: &str) -> ModelSummary {
        model_at(Path::new("test.pyx"), source)
    }

    /// As [`model`], but for a source that lives at a particular path.
    ///
    /// The path is what the companion `.pxd` and any `include` are resolved against, so a test
    /// that cares about either has to use a real file.
    fn model_at(path: &Path, source: &str) -> ModelSummary {
        let source_type = PySourceType::try_from_extension(
            path.extension()
                .and_then(std::ffi::OsStr::to_str)
                .unwrap_or_default(),
        )
        .expect("path should have a Python or Cython extension");
        let options = ParseOptions::from(source_type);
        let parsed: Parsed<ModModule> = parse_unchecked(source, options)
            .try_into_module()
            .expect("source should parse as a module");
        assert_eq!(parsed.errors(), [], "source should parse without errors");

        let locator = Locator::new(source);
        let stylist = Stylist::from_tokens(parsed.tokens(), locator.contents());
        let indexer = Indexer::from_tokens(parsed.tokens(), locator.contents());
        let settings = LinterSettings::for_rules(Vec::<Rule>::new());
        let context = LintContext::new(path, source, &settings);
        let noqa_line_for = NoqaMapping::default();
        let allocator = typed_arena::Arena::new();

        let module = Module {
            kind: ModuleKind::Module,
            name: path.file_stem().and_then(std::ffi::OsStr::to_str),
            source: ModuleSource::File(path),
            python_ast: parsed.suite(),
        };

        let companions = crate::cython_companion::resolve(
            path,
            source_type,
            parsed.suite(),
            PythonVersion::default(),
            &crate::cython_companion::DISK_COMPANION_SOURCE,
        );

        let mut checker = Checker::new(
            &parsed,
            &allocator,
            &settings,
            &noqa_line_for,
            flags::Noqa::Disabled,
            path,
            None,
            module,
            &locator,
            &stylist,
            &indexer,
            source_type,
            None,
            None,
            TargetVersion(None),
            companions.as_companions(),
            &context,
        );

        checker.visit_module(parsed.suite());
        checker.visit_body(parsed.suite());
        checker.visit_deferred();
        checker.visit_exports();
        checker.semantic.mark_cython_companion_references_used();

        let semantic = checker.semantic;
        let scopes = semantic
            .scopes
            .iter()
            .map(|scope| {
                let mut bindings: Vec<_> = scope
                    .bindings()
                    .map(|(name, binding_id)| {
                        let binding = &semantic.bindings[binding_id];
                        BindingSummary {
                            name: name.to_string(),
                            kind: variant_name(&binding.kind),
                            used: binding.is_used(),
                            companion_reference: semantic.is_cython_companion_reference(binding_id),
                        }
                    })
                    .collect();
                bindings.sort_by(|a, b| a.name.cmp(&b.name));
                ScopeSummary {
                    kind: variant_name(&scope.kind),
                    bindings,
                }
            })
            .collect();
        let unresolved = semantic
            .unresolved_references()
            .map(|reference| reference.name(source).to_string())
            .collect();

        ModelSummary {
            scopes,
            unresolved,
            companions_unresolved: semantic.has_unresolved_cython_companion(),
            declarations_may_be_incomplete: semantic.cython_declarations_may_be_incomplete(),
            references_may_be_incomplete: semantic.cython_references_may_be_incomplete(),
        }
    }

    #[test]
    fn cdef_variable() {
        let model = model("cdef int x = 1\n");
        assert_eq!(model.global().binding("x").kind, "CDeclaration");
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn c_level_lvalue_expressions_use_their_bindings() {
        let model = model(
            r#"cdef struct Item:
    int value
cdef void consume(int*):
    pass
cdef int f():
    cdef int value
    cdef Item item
    cdef Item* pointer = &item
    consume(&value)
    pointer.value = 1
    return sizeof(value) + <int>item.value
"#,
        );
        let function = model
            .scopes
            .iter()
            .find(|scope| {
                scope
                    .bindings
                    .iter()
                    .any(|binding| binding.name == "pointer")
            })
            .expect("function scope should contain the C locals");
        assert!(function.binding("value").used);
        assert!(function.binding("item").used);
        assert!(function.binding("pointer").used);
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn cdef_declares_one_name_per_declarator() {
        let model = model("cdef unsigned long *a, b[10]\n");
        assert_eq!(model.global().names(), ["a", "b"]);
        assert_eq!(model.global().binding("a").kind, "CDeclaration");
        assert_eq!(model.global().binding("b").kind, "CDeclaration");
    }

    #[test]
    fn cdef_function_binds_its_parameters_in_its_own_scope() {
        let model = model("cdef int add(int a, int b):\n    return a + b\n");

        assert_eq!(model.global().names(), ["add"]);
        assert_eq!(model.global().binding("add").kind, "CFunctionDefinition");

        let function = model.only_scope("CFunction");
        assert_eq!(function.names(), ["a", "b"]);
        assert_eq!(function.binding("a").kind, "Argument");
        assert!(function.binding("a").used);
        assert!(function.binding("b").used);
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn nameless_c_parameter_binds_nothing() {
        let model = model("cdef void g(int*):\n    pass\n");
        assert_eq!(model.only_scope("CFunction").names(), Vec::<&str>::new());
    }

    #[test]
    fn an_untyped_parameter_of_a_definition_binds_its_name() {
        // `self` parses as the parameter's base type, because Cython's parameter grammar lets the
        // declarator half be empty. In a definition it is the parameter's name.
        let model = model(
            "cdef class Node:\n    cdef Node parent\n    cdef int depth(self):\n        return 0 if self.parent is None else 1\n",
        );

        let function = model.only_scope("CFunction");
        assert_eq!(function.names(), ["self"]);
        assert_eq!(function.binding("self").kind, "Argument");
        assert!(function.binding("self").used, "`self.parent` reads it");
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn untyped_parameters_of_a_definition_are_not_special_to_self() {
        let model = model("cdef int f(a, b):\n    return a + b\n");

        let function = model.only_scope("CFunction");
        assert_eq!(function.names(), ["a", "b"]);
        assert_eq!(function.binding("a").kind, "Argument");
        assert!(function.binding("a").used);
        assert!(function.binding("b").used);
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn a_typed_parameter_still_binds_the_declarator_name() {
        let model = model("ctypedef int node_t\ncdef int f(node_t x):\n    return x\n");

        let function = model.only_scope("CFunction");
        assert_eq!(function.names(), ["x"]);
        assert!(
            model.global().binding("node_t").used,
            "`node_t` is the parameter's type, not its name"
        );
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn a_definition_may_mix_typed_and_untyped_parameters() {
        let model = model("cdef int f(self, int x, y):\n    return x\n");

        let function = model.only_scope("CFunction");
        assert_eq!(function.names(), ["self", "x", "y"]);
        for name in ["self", "x", "y"] {
            assert_eq!(function.binding(name).kind, "Argument");
        }
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn an_untyped_parameter_of_a_definition_shadows_a_type_of_the_same_name() {
        // Cython renames before it resolves, so `node_t` here is the parameter's name even though
        // a type of that name is in scope.
        let model = model("ctypedef int node_t\ncdef int f(node_t):\n    return 0\n");

        assert_eq!(model.only_scope("CFunction").names(), ["node_t"]);
        assert!(!model.global().binding("node_t").used);
    }

    #[test]
    fn a_c_type_keyword_parameter_of_a_definition_binds_nothing() {
        // Cython names this parameter after the type keyword itself. That name can never be a
        // useful reference (`unsigned long` is not even an identifier), so the model binds
        // nothing rather than inventing one.
        let model = model("cdef int f(int):\n    return 0\n");

        assert_eq!(model.only_scope("CFunction").names(), Vec::<&str>::new());
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn an_extern_declaration_keeps_its_parameter_type() {
        // `int foo(char)` declares a parameter of type `char` with no name at all. Reading `char`
        // as a name would both invent a binding and lose the type.
        let model = model("cdef extern from \"x.h\":\n    int foo(char)\n");

        assert_eq!(model.global().names(), ["foo"]);
        assert_eq!(model.global().binding("foo").kind, "CDeclaration");
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn an_extern_declaration_uses_a_named_parameter_type() {
        let model = model("ctypedef int node_t\ncdef extern from \"x.h\":\n    int foo(node_t)\n");

        assert_eq!(model.global().names(), ["foo", "node_t"]);
        assert!(
            model.global().binding("node_t").used,
            "`node_t` is a type here, because a type of that name is in scope"
        );
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn a_pxd_method_declaration_neither_binds_nor_reports_its_parameter_name() {
        // A `.pxd` declares a method without a body, so Cython reads `self` as a type first and
        // falls back to reading it as the parameter's name when no such type exists. Either way
        // the declaration has no scope, so nothing is bound and nothing is undefined.
        let model = model_at(
            Path::new("declaration.pxd"),
            "cdef class Node:\n    cdef int depth(self)\n",
        );

        assert_eq!(model.only_scope("CClass").names(), ["depth"]);
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn cdef_class_attributes_live_in_the_class_scope() {
        let model = model("cdef class Node:\n    cdef int value\n    cdef Node next\n");

        assert_eq!(model.global().names(), ["Node"]);
        assert_eq!(model.global().binding("Node").kind, "CClassDefinition");
        // The extension type is declared before its body, so the self-reference resolves.
        assert!(model.global().binding("Node").used);

        let class = model.only_scope("CClass");
        assert_eq!(class.names(), ["next", "value"]);
        assert_eq!(class.binding("value").kind, "CDeclaration");
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn ctypedef_declares_a_type_name() {
        let model = model("ctypedef unsigned long ulong_t\ncdef ulong_t n\n");
        assert_eq!(model.global().binding("ulong_t").kind, "CTypeDefinition");
        assert!(model.global().binding("ulong_t").used);
    }

    #[test]
    fn unscoped_enum_members_leak_into_the_enclosing_scope() {
        let model = model("cdef enum Flavour:\n    SWEET\n    SOUR = SWEET + 1\n");

        assert_eq!(model.scopes.len(), 1, "an unscoped enum is not a namespace");
        assert_eq!(model.global().names(), ["Flavour", "SOUR", "SWEET"]);
        assert_eq!(model.global().binding("Flavour").kind, "CTypeDefinition");
        assert_eq!(model.global().binding("SWEET").kind, "CEnumMember");
        assert!(model.global().binding("SWEET").used);
    }

    #[test]
    fn scoped_enum_members_stay_in_the_enum() {
        let model = model("cpdef enum class Flavour(int):\n    SWEET\n    SOUR\n");

        assert_eq!(model.global().names(), ["Flavour"]);
        assert_eq!(model.only_scope("CScopedEnum").names(), ["SOUR", "SWEET"]);
    }

    #[test]
    fn struct_members_stay_in_the_struct() {
        let model = model("cdef struct Node:\n    int value\n    Node *next\n");

        assert_eq!(model.global().names(), ["Node"]);
        assert_eq!(model.global().binding("Node").kind, "CTypeDefinition");
        assert_eq!(model.only_scope("CStruct").names(), ["next", "value"]);
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn extern_block_is_not_a_namespace() {
        let model =
            model("cdef extern from \"node.h\":\n    ctypedef int node_t\n    node_t make()\n");

        // A bodyless `node_t make()` is a declaration, not a definition: the parser produces a
        // `StmtCDecl` whose declarator is a function declarator, so there is no body to scope.
        assert_eq!(model.scopes.len(), 1, "an extern block is not a namespace");
        assert_eq!(model.global().names(), ["make", "node_t"]);
        assert_eq!(model.global().binding("make").kind, "CDeclaration");
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn cimport_used_only_inside_a_c_type_counts_as_used() {
        let model = model("from libcpp.vector cimport vector\ncdef vector[int] v\n");

        let vector = model.global().binding("vector");
        assert_eq!(vector.kind, "FromImport");
        assert!(vector.used, "`vector` is used by the declaration of `v`");
    }

    #[test]
    fn cimport_used_only_as_a_c_type_prefix_counts_as_used() {
        let model = model("cimport numpy as np\ncdef np.ndarray arr\n");

        let np = model.global().binding("np");
        assert_eq!(np.kind, "Import");
        assert!(np.used, "`np` is used by the declaration of `arr`");
    }

    #[test]
    fn unused_cimport_counts_as_unused() {
        let model = model("cimport numpy as np\n");
        assert!(!model.global().binding("np").used);
    }

    #[test]
    fn c_type_names_and_null_are_not_undefined() {
        let model = model("cdef Py_ssize_t n = 0\ncdef void *p = NULL\ncdef bint flag = 0\n");
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn an_undeclared_c_type_is_reported() {
        let model = model("cdef MyType value\n");
        assert_eq!(model.unresolved, ["MyType"]);
    }

    #[test]
    fn cast_and_sizeof_use_the_names_they_mention() {
        let model = model(
            "ctypedef int node_t\ncdef object x\ncdef node_t y = <node_t>x\ncdef int n = sizeof(node_t)\n",
        );
        assert!(model.global().binding("node_t").used);
        assert!(model.global().binding("x").used);
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn cppclass_template_parameters_are_visible_to_its_members() {
        let model = model("cdef cppclass Stack[T]:\n    T pop()\n");

        assert_eq!(model.global().names(), ["Stack"]);
        let cpp_class = model.only_scope("CppClass");
        // `this` comes with every C++ class scope; see `Scope.declare_cpp_class` in Cython's
        // `Symtab.py`.
        assert_eq!(cpp_class.names(), ["T", "pop", "this"]);
        assert_eq!(cpp_class.binding("T").kind, "TypeParam");
        assert!(cpp_class.binding("T").used);
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn fused_type_declares_a_type_name() {
        let model = model(
            "ctypedef fused number:\n    int\n    double\ncdef number half(number x):\n    return x\n",
        );
        assert_eq!(model.global().binding("number").kind, "CTypeDefinition");
        assert!(model.global().binding("number").used);
    }

    #[test]
    fn compile_time_def_binds_a_constant() {
        let model = model("DEF MAX_SIZE = 1024\ncdef int buffer[MAX_SIZE]\n");
        assert_eq!(
            model.global().binding("MAX_SIZE").kind,
            "CCompileTimeConstant"
        );
        assert!(model.global().binding("MAX_SIZE").used);
    }

    #[test]
    fn for_from_binds_its_target() {
        let model = model("cdef int n = 10\ncdef int i\nfor i from 0 <= i < n:\n    pass\n");
        assert_eq!(model.global().binding("i").kind, "LoopVar");
        assert!(model.global().binding("n").used);
    }

    #[test]
    fn cdef_functions_may_be_defined_in_either_order() {
        let model = model(
            "cdef int first(int n):\n    return second(n)\ncdef int second(int n):\n    return n\n",
        );
        assert!(model.global().binding("second").used);
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    /// Load one of the companion fixtures and summarize the model built for it.
    ///
    /// These need real files on disk, because the point is what Ruff finds next to the source.
    fn companion_model(name: &str) -> ModelSummary {
        let path = Path::new("resources/test/fixtures/cython/companion").join(name);
        let source = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("failed to read {}: {error}", path.display()));
        model_at(&path, &source)
    }

    #[test]
    fn companion_pxd_declarations_resolve_in_the_pyx() {
        // `declared.pyx` names `printf`, `counter`, `ulong_t`, `Flavour` and `SWEET`, every one of
        // which is declared only in `declared.pxd`.
        let model = companion_model("declared.pyx");
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn companion_pxd_declarations_are_not_bindings_of_the_pyx() {
        // The names come from another file, so nothing in this one binds them. That is what stops
        // a declaration in the `.pxd` and its implementation in the `.pyx` from looking like a
        // redefinition, and a `cimport` in the `.pxd` from looking like an unused import here.
        let model = companion_model("declared.pyx");
        assert_eq!(model.global().names(), ["scale", "taste", "widen"]);
    }

    #[test]
    fn a_cdef_class_split_across_the_pair_is_bound_once() {
        // `Node` is declared in `split_class.pxd` and implemented in `split_class.pyx`. Only the
        // `.pyx` binds it, so there is nothing for a redefinition check to object to, and the
        // attributes the `.pxd` declares are reached through `self` rather than by name.
        let model = companion_model("split_class.pyx");
        assert_eq!(model.global().names(), ["Node", "head"]);
        assert_eq!(model.global().binding("Node").kind, "CClassDefinition");

        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn a_pyx_without_a_companion_still_reports_undefined_names() {
        // A `.pyx` with no `.pxd` beside it is the common case, not a failure: Cython looks for
        // one with `need_pxd=0` and carries on when there is none. Suppressing here would switch
        // undefined-name reporting off for most Cython files.
        let model = companion_model("lonely.pyx");
        assert_eq!(model.unresolved, ["counter"]);
    }

    #[test]
    fn included_declarations_resolve() {
        let model = companion_model("with_include.pyx");
        assert_eq!(model.unresolved, Vec::<String>::new());
        assert_eq!(model.global().names(), ["use"]);
    }

    #[test]
    fn included_c_types_mark_cimports_used() {
        let model = companion_model("include_c_type.pyx");
        assert!(model.global().binding("const_char").companion_reference);
    }

    #[test]
    fn a_missing_include_suppresses_undefined_names() {
        // `missing_include.pyx` refers to `gone`, which nothing declares. Cython reports a missing
        // include as an error, so its contents are genuinely unknown and `gone` might have been in
        // it. The model therefore treats the name as external, not undefined.
        let model = companion_model("missing_include.pyx");
        assert!(model.companions_unresolved);
        assert!(model.unresolved.is_empty());
    }

    #[test]
    fn a_self_including_file_terminates() {
        let model = companion_model("cyclic.pyx");
        assert!(!model.companions_unresolved);
        assert_eq!(model.unresolved, Vec::<String>::new());
    }

    #[test]
    fn an_unparsable_companion_suppresses_undefined_names() {
        let model = companion_model("unparsable.pyx");
        assert!(model.companions_unresolved);
    }

    #[test]
    fn a_python2_statement_resolves_references_but_declares_nothing() {
        let model = model("raise ValueError, undefined\nraise ValueError, code[namespace]\n");
        assert!(!model.declarations_may_be_incomplete);
        assert!(!model.references_may_be_incomplete);
    }

    #[test]
    fn a_python2_tuple_parameter_definition_hides_its_name() {
        let model = model("def unpack((left, right)):\n    return left\n");
        assert!(model.declarations_may_be_incomplete);
        assert!(model.references_may_be_incomplete);
    }
}
