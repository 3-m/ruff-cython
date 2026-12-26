# Test: RUF045 - implicit-class-var-in-dataclass
# not-applicable(cdef): cython error "Cdef functions cannot take arbitrary decorators."
# not-applicable(cpdef): cython error "Cdef functions cannot take arbitrary decorators."

import cython
from dataclasses import dataclass, field

@dataclass
class C:
    # Error: no annotation, should use ClassVar
    no_annotation = "foo"  # RUF045
    missing = None  # RUF045
    field_attr = field()  # RUF045

    # OK: with annotation
    with_annotation: str
    with_annotation_and_default: int = 42

# Python dataclass in .pyx
@dataclass
class CythonDataclass:
    # Error: implicit class var
    implicit_var = 10  # RUF045
    
    # OK: type annotated
    explicit_var: int

# Negative case: regular Python class (not dataclass)
class RegularClass:
    no_annotation = "bar"  # Not a dataclass, so no violation

# Cython context: a dataclass extension type
@dataclass
cdef class CythonOnlyClass:
    implicit_var = 10  # RUF045
    cdef str c
    c = "hello"

# A module-level C declaration does not annotate a class-body assignment.
cdef str module_field

@dataclass
cdef class ModuleFieldClass:
    module_field = "class field"  # RUF045

# A declaration in another extension type does not annotate this class body.
cdef class DeclaringClass:
    cdef str shared

@dataclass
cdef class SeparateClass:
    shared = "separate class field"  # RUF045

# Decorator-based extension types retain ordinary annotation behaviour.
@dataclass
@cython.cclass
class DecoratedCClass:
    annotated: str = "hello"
