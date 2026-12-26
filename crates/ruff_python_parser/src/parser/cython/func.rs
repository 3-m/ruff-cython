//! Parsing for Cython definitions with a body: `cdef`/`cpdef` functions, extension types and the
//! legacy `property` block. A `def` keeps its Python node, and C-typed parameters are attached
//! through [`ast::Parameter::cython`].

use ruff_python_ast::token::TokenKind;
use ruff_python_ast::{
    self as ast, AtomicNodeIndex, CClassOptions, CDeclarator, CDefKind, CLongness, CNoneCheck,
    CParameterType, CSignedness, CType, CVisibility, DecoratorList, Stmt,
};
use ruff_text_size::TextSize;
use thin_vec::ThinVec;

use crate::ParseErrorType;
use crate::parser::cython::CYTHON_DECLARATION_KEYWORDS;
use crate::parser::cython::attach_c_decorators;
use crate::parser::cython::decl::{CDeclaratorContext, CTypePosition};
use crate::parser::cython::r#extern::CDefinitionKeyword;
use crate::parser::progress::ParserProgress;
use crate::parser::statement::Clause;
use crate::parser::{FunctionKind, Parser, RecoveryContextKind};

impl Parser<'_> {
    /// Parses the Cython definitions that the Python grammar cannot express, returning `None` and
    /// leaving the parser where it started if the statement is not one of them.
    ///
    /// This covers a `cdef`/`cpdef` function with a body, an extension type, a legacy `property`
    /// block, and any of those written with decorators in front. A decorator may equally introduce
    /// a Python `def` or `class`, so a decorated statement that turns out not to be Cython-only is
    /// handed back untouched for the Python grammar to parse.
    pub(in crate::parser) fn try_parse_cython_definition(&mut self) -> Option<Stmt> {
        // test_err cython_decorated_cdef_block
        // # parse_options: {"mode": "cython"}
        // @decorator
        // cdef:
        //     int x
        //     int y

        // test_ok cython_decorated_single_declaration_block
        // # parse_options: {"mode": "cython"}
        // @decorator
        // cdef:
        //     int x
        let start = self.node_start();

        if self.at(TokenKind::At) {
            let checkpoint = self.checkpoint();
            let decorators = self.parse_decorator_list();

            if let Some(statement) = self.try_parse_c_definition(start, decorators) {
                return Some(statement);
            }

            self.rewind(checkpoint);
            return None;
        }

        if self.at_c_property() {
            return Some(Stmt::CProperty(self.parse_c_property(start)));
        }

        self.try_parse_c_definition(start, DecoratorList::new())
    }

    /// Parses a `cdef`, `cpdef` or `ctypedef` statement that introduces a definition, with
    /// `decorators` already parsed and `start` pointing at the first of them.
    pub(in crate::parser) fn try_parse_c_definition(
        &mut self,
        start: TextSize,
        decorators: DecoratorList,
    ) -> Option<Stmt> {
        // test_ok cython_decorated_c_definition
        // # parse_options: {"mode": "cython"}
        // @decorator
        // cdef class Extension:
        //     pass
        // @first
        // @second.attribute
        // @third("argument",
        //        "continued on the next line")
        // cpdef int overridable(int x):
        //     return x
        // @cython.binding(True)
        // ctypedef class builtins.list [object PyListObject]:
        //     pass
        // @decorator
        // cdef int module_level_variable
        // cdef class WithMembers:
        //     @staticmethod
        //     def python_method(x):
        //         return x
        //     @staticmethod
        //     cdef int c_method(int x):
        //         return x
        //     @property
        //     def value(self):
        //         return 1
        let kind = match self.current_token_text() {
            "cdef" if self.at(TokenKind::Identifier) => CDefKind::Cdef,
            "cpdef" if self.at(TokenKind::Identifier) => CDefKind::Cpdef,
            // A `ctypedef` introduces a definition of its own only when it is followed by `class`;
            // every other spelling is a type alias, which belongs elsewhere.
            "ctypedef" if self.at(TokenKind::Identifier) => CDefKind::Implicit,
            _ => return None,
        };
        let is_ctypedef = self.current_token_text() == "ctypedef";

        if let Some(class) = self.try_parse_c_class_definition(start, &decorators, is_ctypedef) {
            return Some(class);
        }

        if is_ctypedef {
            return None;
        }

        // A declaration and a function definition are told apart only by the `:` that opens a
        // suite, which is far past the point where the two can share a parse. Declarations are
        // tried first because that path also recognizes the `cdef:` and `cdef nogil:` blocks,
        // which would otherwise look like a function whose return type is missing.
        //
        // Those blocks are the one thing this path can parse but cannot carry decorators, so
        // `attach_c_decorators` hands a decorated one back as `None`. The caller rewinds, and the
        // decorators are reported like decorators on any other statement that is not a definition.
        if let Some(declaration) = self.try_parse_c_declaration() {
            return attach_c_decorators(declaration, decorators, false);
        }

        self.try_parse_c_function_definition(start, decorators, kind)
    }

    /// Parses a `cdef`/`cpdef` function that has a body, returning `None` and leaving the parser
    /// where it started for anything else.
    ///
    /// The parser is positioned at the `cdef` or `cpdef` keyword.
    fn try_parse_c_function_definition(
        &mut self,
        start: TextSize,
        decorators: DecoratorList,
        kind: CDefKind,
    ) -> Option<Stmt> {
        // test_ok cython_cdef_function_definition
        // # parse_options: {"mode": "cython"}
        // cdef int square(int x):
        //     return x * x
        // cdef inline int clamp(int v, int lo, int hi) except? -1 nogil:
        //     return v
        // cdef inline inline int repeated(int v):
        //     return v
        // cpdef double area(double r):
        //     return 3.14 * r * r
        // cdef void log(const char *message) nogil:
        //     pass
        // cdef api int exported(int x):
        //     return x
        // cdef public void visible():
        //     pass
        // cdef untyped(x, y):
        //     return x
        // cdef int renamed "c_name"(int x):
        //     return x
        // @decorator
        // cpdef int decorated(int x):
        //     return x
        let checkpoint = self.checkpoint();
        self.bump(TokenKind::Identifier);

        let definition = self.parse_c_function_definition(start, decorators, kind);
        if definition.is_none() {
            self.rewind(checkpoint);
        }
        definition
    }

    /// Parses everything after the `cdef`/`cpdef` keyword of a function definition.
    fn parse_c_function_definition(
        &mut self,
        start: TextSize,
        decorators: DecoratorList,
        kind: CDefKind,
    ) -> Option<Stmt> {
        let visibility = self.parse_c_definition_visibility();
        let api = self.eat_cython_keyword("api");

        self.parse_c_function_definition_after_prefix(start, decorators, kind, visibility, api)
    }

    /// Parses a function definition from the point where its visibility and `api` prefix have
    /// already been read.
    fn parse_c_function_definition_after_prefix(
        &mut self,
        start: TextSize,
        decorators: DecoratorList,
        kind: CDefKind,
        visibility: CVisibility,
        api: bool,
    ) -> Option<Stmt> {
        if self.at_non_function_keyword() {
            return None;
        }

        let mut inline_count = 0u32;
        let mut progress = ParserProgress::default();
        while self.eat_cython_keyword("inline") {
            progress.assert_progressing(self);
            inline_count = inline_count.saturating_add(1);
        }

        let return_type = self.parse_c_base_type(CTypePosition::BeforeDeclarator);
        let has_return_type = c_type_is_present(&return_type);
        let declarator = self.parse_c_declarator(CDeclaratorContext::declaration(visibility));

        // A `->` annotation here is an error, because a C function's return type is the base type
        // written in front of the declarator. Cython reports it and then parses and discards the
        // annotation so that the rest of the definition is still understood, and so does this
        // parser. The annotation is an arbitrary expression, and comes last, after any exception
        // specification or GIL modifier. If this turns out not to be a definition, the caller's
        // rewind discards the error along with everything else.
        if self.at(TokenKind::Rarrow) {
            let start = self.node_start();
            self.bump(TokenKind::Rarrow);
            self.parse_conditional_expression_or_higher();
            self.add_error(
                ParseErrorType::OtherError(
                    "A C function's return type is written before its name, not as a `->` \
                     annotation"
                        .to_string(),
                ),
                self.node_range(start),
            );
        }

        if !declarator.is_function_declaration() {
            return None;
        }

        // Only a `:` makes this a definition. Without one the statement is a declaration, which
        // the caller has already tried.
        if !self.at(TokenKind::Colon) {
            return None;
        }
        self.bump(TokenKind::Colon);

        let body = self.parse_body(Clause::FunctionDef);

        Some(Stmt::CFunctionDef(ast::StmtCFunctionDef {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            payload: Box::new(ast::CFunctionDefPayload {
                return_type: has_return_type.then(|| Box::new(return_type)),
                declarator,
                decorator_list: decorators,
                kind,
                visibility,
                api,
                inline_count,
            }),
            body,
        }))
    }

    /// Parses a definition inside a `cdef:` block, where the block itself supplied the `cdef`
    /// keyword that such a definition would otherwise carry.
    ///
    /// Cython parses the body of a `cdef` block with the same dispatch it uses after a bare `cdef`
    /// keyword, so an extension type, a struct, an enum and a C function with a body are all
    /// allowed there, each written without a keyword of its own:
    ///
    /// ```cython
    /// cdef public:
    ///     struct Foo:
    ///         int i
    ///     void reset():
    ///         pass
    /// ```
    ///
    /// Returns `None` and leaves the parser where it started if the statement is not one of these.
    pub(in crate::parser) fn try_parse_c_block_definition(
        &mut self,
        start: TextSize,
    ) -> Option<Stmt> {
        // test_ok cython_cdef_block_definition
        // # parse_options: {"mode": "cython"}
        // cdef:
        //     struct PrivFoo:
        //         int i
        //     int priv_i
        //     void priv_f():
        //         pass
        // cdef public:
        //     int pub_v
        //     void pub_f():
        //         pass
        //     class PubBlarg [object PubBlargObj, type PubBlargType]:
        //         pass
        // cdef api:
        //     void api_f():
        //         pass
        //     ctypedef public class Bar [type PyBar_Type, object PyBarObject]:
        //         pass
        // cdef public api:
        //     int pub_api_f(int x) except -1 nogil:
        //         return x
        // cdef nogil:
        //     enum Color:
        //         RED
        let checkpoint = self.checkpoint();

        let definition = self.parse_c_block_definition(start);
        if definition.is_none() {
            self.rewind(checkpoint);
        }
        definition
    }

    /// Parses the body of [`Parser::try_parse_c_block_definition`], which owns the rewinding.
    fn parse_c_block_definition(&mut self, start: TextSize) -> Option<Stmt> {
        // test_err cython_cdef_return_annotation
        // # parse_options: {"mode": "cython"}
        // cdef f() -> int:
        //     pass
        // cdef int g() except -1 -> object:
        //     pass

        // A statement inside the block may still narrow the visibility the block set, as in
        // `cdef:\n    public int shared`, so the prefix is read here rather than inherited.
        let visibility = self.parse_c_definition_visibility();
        let api = self.eat_cython_keyword("api");

        if self.at(TokenKind::Class) {
            return self.parse_c_class_definition(
                start,
                DecoratorList::new(),
                visibility,
                api,
                false,
            );
        }

        if self.at_non_function_keyword() {
            return self.parse_c_definition_body(start, CDefinitionKeyword::Cdef, visibility, api);
        }

        self.parse_c_function_definition_after_prefix(
            start,
            DecoratorList::new(),
            CDefKind::Implicit,
            visibility,
            api,
        )
    }

    /// Parses an extension type, returning `None` and leaving the parser where it started if the
    /// statement is not one.
    ///
    /// The parser is positioned at the `cdef`, `cpdef` or `ctypedef` keyword.
    pub(in crate::parser) fn try_parse_c_class_definition(
        &mut self,
        start: TextSize,
        decorators: &DecoratorList,
        is_ctypedef: bool,
    ) -> Option<Stmt> {
        // test_ok cython_cdef_class
        // # parse_options: {"mode": "cython"}
        // cdef class Vector:
        //     cdef double x, y
        // cdef class Sub(Vector):
        //     pass
        // cdef class Named [object PyNamedObject, type PyNamed_Type]:
        //     pass
        // cdef public class Exposed(Vector) [object PyExposedObject, type PyExposed_Type]:
        //     pass
        // ctypedef class __builtin__.list [object PyListObject, check_size ignore]:
        //     pass
        // cdef extern class builtins.Exception as Exc [object PyBaseExceptionObject]
        // cdef extern class mod.Thing as Thing:
        //     pass
        // @decorator
        // cdef class Decorated:
        //     pass
        // cdef class MultipleBases(Vector, Sub):
        //     pass
        // cdef class TrailingComma(Vector,):
        //     pass
        // cdef class EmptyBases():
        //     pass
        let checkpoint = self.checkpoint();
        self.bump(TokenKind::Identifier);

        let visibility = self.parse_c_definition_visibility();
        let api = self.eat_cython_keyword("api");

        let class = if self.at(TokenKind::Class) {
            self.parse_c_class_definition(start, decorators.clone(), visibility, api, is_ctypedef)
        } else {
            None
        };

        match class {
            Some(class) => Some(class),
            _ => {
                self.rewind(checkpoint);
                None
            }
        }
    }

    /// Parses an extension type, with the parser positioned at the `class` keyword.
    ///
    /// The parts after the name come in a fixed order: the dotted name, an `as` alias, a
    /// parenthesised base class and an option bracket, as in
    ///
    /// ```cython
    /// cdef extern class builtins.Exception as Exc [object PyBaseExceptionObject]
    /// ```
    ///
    /// The body is optional, because a `.pxd` file describes an extension type that is defined
    /// elsewhere and so writes nothing but the header line.
    pub(in crate::parser) fn parse_c_class_definition(
        &mut self,
        start: TextSize,
        decorators: DecoratorList,
        visibility: CVisibility,
        api: bool,
        is_ctypedef: bool,
    ) -> Option<Stmt> {
        self.bump(TokenKind::Class);

        let mut module_path = Vec::new();
        let mut name = self.parse_identifier();
        let mut progress = ParserProgress::default();
        while self.eat(TokenKind::Dot) {
            progress.assert_progressing(self);
            module_path.push(name);
            name = self.parse_identifier();
        }

        let as_name = self.eat(TokenKind::As).then(|| self.parse_identifier());

        let bases = self.parse_c_bases();

        let options = self
            .at(TokenKind::Lsqb)
            .then(|| self.parse_c_class_options());

        let (has_body, body) = if self.eat(TokenKind::Colon) {
            (true, self.parse_body(Clause::Class))
        } else {
            if !self.eat(TokenKind::Newline) && !self.at(TokenKind::EndOfFile) {
                return None;
            }
            (false, ThinVec::new())
        };

        Some(Stmt::CClassDef(ast::StmtCClassDef {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            payload: Box::new(ast::CClassDefPayload {
                module_path: module_path.into_boxed_slice(),
                name,
                as_name,
                bases,
                options,
                decorator_list: decorators,
                visibility,
                api,
                is_ctypedef,
                has_body,
            }),
            body,
        }))
    }

    /// Parses the option bracket of an extension type, which the parser is positioned at.
    ///
    /// The three options may be written in any order.
    fn parse_c_class_options(&mut self) -> CClassOptions {
        let start = self.node_start();
        self.bump(TokenKind::Lsqb);

        let mut objstruct_name = None;
        let mut typeobj_name = None;
        let mut check_size = None;

        // test_err cython_c_class_unknown_option
        // # parse_options: {"mode": "cython"}
        // cdef class Foo [object FooObject, size Bar]:
        //     pass
        self.parse_comma_separated_list(RecoveryContextKind::ListElements, |parser| {
            // `type` is a soft keyword in Python, so it reaches the parser as its own token even
            // though it is an ordinary word everywhere else in Cython's grammar.
            let option = match parser.current_token_kind() {
                TokenKind::Type => &mut typeobj_name,
                TokenKind::Identifier if parser.current_token_text() == "object" => {
                    &mut objstruct_name
                }
                TokenKind::Identifier if parser.current_token_text() == "check_size" => {
                    &mut check_size
                }
                _ => {
                    parser.add_error(
                        ParseErrorType::OtherError(
                            "Expected `object`, `type` or `check_size`".to_string(),
                        ),
                        parser.current_token_range(),
                    );
                    parser.bump_any();
                    return;
                }
            };
            parser.bump_any();
            *option = Some(parser.parse_identifier());
        });
        self.expect(TokenKind::Rsqb);

        CClassOptions {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            objstruct_name,
            typeobj_name,
            check_size,
        }
    }

    /// Returns `true` if the parser is at the header of a legacy `property` block.
    ///
    /// `property` is an ordinary name in every other position, so the whole of `property NAME:`
    /// has to be seen before the statement can be told apart from an expression.
    pub(in crate::parser) fn at_c_property(&mut self) -> bool {
        // test_ok cython_property_expressions
        // # parse_options: {"mode": "cython"}
        // property = type
        // property(type)
        // property[match]
        // property.case
        // property + type
        // property: type
        // property[case:]

        // test_ok property_expressions_python
        // property = type
        // property(type)
        // property[match]
        // property.case
        // property + type
        // property: type
        // property[case:]

        // test_ok cython_pure_property_expressions
        // # parse_options: {"mode": "cython-pure"}
        // property = type
        // property(type)
        // property[match]
        // property.case
        // property + type
        // property: type
        // property[case:]

        // test_err cython_property_missing_colon
        // # parse_options: {"mode": "cython"}
        // property name
        // property type
        // property match
        // property case

        // test_err cython_property_hard_keyword
        // # parse_options: {"mode": "cython"}
        // cdef class Shape:
        //     property class:
        //         def __get__(self):
        //             return 1

        // test_err property_block_python
        // class Shape:
        //     property name:
        //         def __get__(self):
        //             return 1
        //     property type:
        //         def __get__(self):
        //             return 1
        //     property match:
        //         def __get__(self):
        //             return 1
        //     property case:
        //         def __get__(self):
        //             return 1

        // test_err cython_pure_property_block
        // # parse_options: {"mode": "cython-pure"}
        // class Shape:
        //     property name:
        //         def __get__(self):
        //             return 1
        //     property type:
        //         def __get__(self):
        //             return 1
        //     property match:
        //         def __get__(self):
        //             return 1
        //     property case:
        //         def __get__(self):
        //             return 1
        self.at_cython_keyword("property")
            && matches!(
                self.peek2(),
                (kind, TokenKind::Colon)
                    if kind == TokenKind::Identifier || kind.is_soft_keyword()
            )
    }

    /// Parses a legacy `property NAME:` block.
    ///
    /// Cython has kept this Pyrex-era spelling working inside extension types, where the modern
    /// `@property` decorator was not originally available. Each accessor is an ordinary `def`.
    fn parse_c_property(&mut self, start: TextSize) -> ast::StmtCProperty {
        // test_ok cython_property_block
        // # parse_options: {"mode": "cython"}
        // cdef class Shape:
        //     property area:
        //         def __get__(self):
        //             return self._area
        //         def __set__(self, double value):
        //             self._area = value
        //     property name:
        //         """The shape's name."""
        //         def __get__(self):
        //             return self._name

        // test_ok cython_property_soft_keyword_names
        // # parse_options: {"mode": "cython"}
        // cdef class Shape:
        //     property type:
        //         def __get__(self):
        //             return 1
        //     property match:
        //         def __get__(self):
        //             return 1
        //     property case:
        //         def __get__(self):
        //             return 1
        self.bump(TokenKind::Identifier);
        let name = self.parse_identifier();
        self.expect(TokenKind::Colon);
        let body = self.parse_body(Clause::Class);

        ast::StmtCProperty {
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            name,
            body,
        }
    }

    /// Consumes a parenthesised group that was offered as a parameter but could not be parsed as
    /// a C tuple type, so that the surrounding parameter list keeps making progress.
    ///
    /// A parameter list accepts `(` as the start of a parameter only in Cython, where it opens a
    /// C tuple type such as the `(int, double)` of `def indexing((int, double) xy): ...`. Python 2
    /// also allowed a parenthesised parameter, spelled `def f((a, b)): ...`. A `def` statement
    /// written that way is recognized before its parameters are parsed (see
    /// [`Parser::at_python2_tuple_parameter_definition`]); anywhere else, such as in a `lambda`,
    /// the group is consumed and reported so that the parameter list keeps making progress.
    pub(in crate::parser) fn recover_from_unparsable_parenthesized_parameter(
        &mut self,
        function_kind: FunctionKind,
    ) {
        if !self.at_c_parenthesized_parameter(function_kind) {
            return;
        }

        let start = self.node_start();
        let mut depth = 0u32;

        let mut progress = ParserProgress::default();
        while !self.at(TokenKind::EndOfFile) {
            progress.assert_progressing(self);
            match self.current_token_kind() {
                TokenKind::Lpar | TokenKind::Lsqb | TokenKind::Lbrace => depth += 1,
                TokenKind::Rpar | TokenKind::Rsqb | TokenKind::Rbrace => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        self.bump_any();
                        break;
                    }
                }
                _ => {}
            }
            self.bump_any();
        }

        self.add_error(
            ParseErrorType::OtherError("Expected a parameter".to_string()),
            self.node_range(start),
        );
    }

    /// Returns `true` if the parser is at a parameter whose C type is a tuple, as in
    /// `def indexing((int, double) xy): ...`.
    ///
    /// Every other parameter starts with a name, so the opening parenthesis is the one shape of
    /// parameter the Python grammar has no reason to expect.
    pub(in crate::parser) fn at_c_parenthesized_parameter(
        &self,
        function_kind: FunctionKind,
    ) -> bool {
        self.allows_c_syntax()
            && function_kind == FunctionKind::FunctionDef
            && self.at(TokenKind::Lpar)
    }

    /// Parses a `def` parameter that is written with a C type, returning `None` and leaving the
    /// parser where it started for an ordinary Python parameter.
    ///
    /// A Cython `def` function may type its parameters the C way, as in
    /// `def encode(char *text, int limit)`. The name stays on the Python
    /// [`ast::Parameter`] so that rules which only look at names keep working; the type, the
    /// pointer and array structure around the name, and any `not None` clause are attached
    /// through [`ast::Parameter::cython`].
    pub(in crate::parser) fn try_parse_c_typed_parameter(
        &mut self,
        start: TextSize,
        function_kind: FunctionKind,
        kind: ast::ParameterKind,
    ) -> Option<ast::Parameter> {
        // test_ok cython_def_typed_parameters
        // # parse_options: {"mode": "cython"}
        // def encode(char *text, int limit):
        //     return text
        // def mixed(self, int count, name, double ratio=1.0):
        //     return count
        // def checked(list items not None, dict mapping or None):
        //     return items
        // def templated(vector[int] values, np.ndarray[double, ndim=2] matrix):
        //     return values
        // def annotated(int x, y: int, *args, **kwargs):
        //     return x
        // def positional(int a, /, int b, *, int c):
        //     return a
        if !self.allows_c_syntax() {
            return None;
        }

        let checkpoint = self.checkpoint();

        let parameter = self.parse_c_typed_parameter(start, function_kind, kind);

        match parameter {
            Some(parameter) => Some(parameter),
            _ => {
                self.rewind(checkpoint);
                None
            }
        }
    }

    /// Parses one `def` parameter as a C declaration, returning `None` if it turns out to be an
    /// ordinary Python parameter after all.
    fn parse_c_typed_parameter(
        &mut self,
        start: TextSize,
        function_kind: FunctionKind,
        kind: ast::ParameterKind,
    ) -> Option<ast::Parameter> {
        let base_type = self.parse_c_base_type(CTypePosition::BeforeDeclarator);
        let declarator = self.parse_c_declarator(CDeclaratorContext::parameter());

        // `not None` and `or None` say whether `None` may be passed for a parameter whose type is
        // an extension type, as in `def draw(Shape shape not None)`.
        let none_check = match self.current_token_kind() {
            TokenKind::Not | TokenKind::Or if self.peek() == TokenKind::None => {
                let kind = if self.at(TokenKind::Not) {
                    CNoneCheck::NotNone
                } else {
                    CNoneCheck::OrNone
                };
                self.bump_any();
                self.bump(TokenKind::None);
                kind
            }
            _ => CNoneCheck::Unspecified,
        };

        let has_base_type = c_type_is_present(&base_type);

        // Nothing Cython-specific was written, so the parameter is plain Python and keeps the
        // Python parser's own error reporting, default handling and annotation support.
        if !has_base_type && none_check == CNoneCheck::Unspecified && is_plain_name(&declarator) {
            return None;
        }

        // Cython's own grammar requires a `def` parameter to be named; an unnamed C declarator
        // such as the `int*` of `cdef void f(int*)` is only allowed where no name is needed.
        let name = declarator.name()?.clone();
        let cython_range = self.node_range(start);

        // A lambda's parameter list is terminated by `:`, so only a `def` may annotate.
        let annotation = (function_kind == FunctionKind::FunctionDef && self.eat(TokenKind::Colon))
            .then(|| Box::new(self.parse_conditional_expression_or_higher().expr));

        Some(ast::Parameter {
            kind,
            default: None,
            range: self.node_range(start),
            node_index: AtomicNodeIndex::NONE,
            name,
            annotation,
            cython: Some(Box::new(CParameterType {
                range: cython_range,
                node_index: AtomicNodeIndex::NONE,
                base_type: has_base_type.then(|| Box::new(base_type)),
                // The declarator is kept only for the structure it adds around the name, which a
                // plain `int x` has none of.
                declarator: (!is_plain_name(&declarator)).then(|| Box::new(declarator)),
                none_check,
            })),
        })
    }

    /// Returns `true` if the parser is at a keyword that starts a definition owned by another part
    /// of the Cython grammar rather than the base type of a function.
    fn at_non_function_keyword(&mut self) -> bool {
        match self.current_token_kind() {
            TokenKind::Class | TokenKind::From | TokenKind::Import => true,
            TokenKind::Identifier => {
                CYTHON_DECLARATION_KEYWORDS.contains(&self.current_token_text())
            }
            _ => false,
        }
    }
}

/// Returns `true` if `declarator` is nothing but a name, which is what a Python parameter looks
/// like once it has been read as a C declarator.
fn is_plain_name(declarator: &CDeclarator) -> bool {
    match declarator {
        CDeclarator::Name(node) => {
            node.name.is_some()
                && node.cname.is_none()
                && node.default.is_none()
                && node.calling_convention == ast::CCallingConvention::Unspecified
        }
        _ => false,
    }
}

/// Returns `true` if `base_type` records that no type was written at all.
/// Determines whether a parsed base type represents an actual type or is the empty sentinel
/// produced when no type keyword was found (e.g., in `def f(x)` where `x` is a parameter name).
///
/// A basic-type keyword such as `unsigned` is treated as present even without a name,
/// because `cdef unsigned long long n:` is valid (the keyword `n` is parsed as part of the
/// longness, and the declarator captures the actual name).
pub(in crate::parser) fn c_type_is_present(base_type: &CType) -> bool {
    match base_type {
        CType::Name(node) => {
            node.is_basic
                || !node.path.is_empty()
                || node.name.is_some()
                || node.is_complex
                || node.signedness != CSignedness::Unspecified
                || node.longness != CLongness::Unspecified
        }
        _ => true,
    }
}
