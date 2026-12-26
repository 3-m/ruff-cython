# RET503: implicit-return

# Python baseline
def error_implicit():  # RET503
    x = 1
    if x:
        return 1

# cdef function - object return required
cdef object cdef_error():  # RET503
    cdef int x = 1
    if x:
        return 2

# cpdef function - object return required
cpdef object cpdef_error():  # RET503
    cdef int x = 1
    if x:
        return 2

ctypedef int myint

cdef myint g(bint flag):  # no diagnostic
    if flag:
        return 1

# cdef class method
cdef class CythonClass:
    def method(self):  # RET503
        x = 1
        if x:
            return 1

# OK: explicit return
def ok_explicit():
    if 1:
        return 1
    return 2

# An untyped `cdef` function returns a Python object, so a missing `return` is implicit.
cdef untyped_error(bint flag):  # RET503
    if flag:
        return 1

# A function returning a C value or `void` implicitly returns a zero value or nothing, and
# `return None` would not compile, so there's nothing to add.
cdef int c_int_ok(bint flag):  # no diagnostic
    if flag:
        return 1

cdef bint c_bint_ok(int x):  # no diagnostic
    if x:
        return True

cdef void c_void_ok(bint flag):  # no diagnostic
    if flag:
        return

# A function returning an extension type returns a Python object, so `return None` is valid.
cdef CythonClass extension_type_error(bint flag):  # RET503
    if flag:
        return CythonClass()


import cython
import external_types
from external_types cimport ImportedType
cimport external_types as c_types
cimport cython as c_cython
from typing import Optional, Union


# Python-style annotations also determine C return types in Cython.
@cython.ccall
def pure_c_return(flag: cython.bint) -> cython.int:  # no diagnostic
    if flag:
        return 1


@cython.cfunc
def annotated_c_return(flag) -> cython.double:  # no diagnostic
    if flag:
        return 1.0


@cython.ccall
def annotated_builtin_return(flag) -> float:  # no diagnostic
    if flag:
        return 1.0


@cython.ccall
def annotated_object_return(flag) -> cython.object:  # RET503
    if flag:
        return 1


def annotated_union_return(flag) -> Optional[float]:  # RET503
    if flag:
        return 1.0


@cython.annotation_typing(False)
def disabled_annotation_typing(flag) -> cython.int:  # RET503
    if flag:
        return 1


# Cython maps builtin bool annotations to bint for C functions, not ordinary def functions.
@cython.ccall
def annotated_bool_return(flag) -> bool:  # no diagnostic
    if flag:
        return True


def python_bool_return(flag) -> bool:  # RET503
    if flag:
        return True


def python_float_return(flag) -> float:  # RET503
    if flag:
        return 1.0


# Typedefs of Python object types still permit an explicit return None.
ctypedef object ObjectAlias
ctypedef ObjectAlias NestedObjectAlias
ctypedef CythonClass ExtensionAlias


@cython.ccall
def c_alias_return(flag) -> myint:  # no diagnostic
    if flag:
        return 1


@cython.ccall
def object_alias_return(flag) -> ObjectAlias:  # RET503
    if flag:
        return 1


@cython.cfunc
def nested_object_alias_return(flag) -> NestedObjectAlias:  # RET503
    if flag:
        return 1


@cython.ccall
def extension_alias_return(flag) -> ExtensionAlias:  # RET503
    if flag:
        return CythonClass()


# Pure-mode typedef aliases preserve the return type they name.
PureInt = cython.typedef(cython.int)
PureIntAlias = cython.typedef(PureInt)
PureObject = cython.typedef(object)
PureExtension = cython.typedef(CythonClass)


@cython.ccall
def pure_int_alias_return(flag) -> PureIntAlias:  # no diagnostic
    if flag:
        return 1


@cython.ccall
def pure_object_alias_return(flag) -> PureObject:  # RET503
    if flag:
        return 1


@cython.ccall
def pure_extension_alias_return(flag) -> PureExtension:  # RET503
    if flag:
        return CythonClass()


# Unresolved module types are not evidence that the return type holds a C value.
@cython.ccall
def imported_alias_return(flag) -> external_types.ObjectAlias:  # RET503
    if flag:
        return 1


# A cimport does not expose whether an imported type is a C value or a Python object.
@cython.ccall
def cimported_return(flag) -> ImportedType:  # no diagnostic
    if flag:
        return 1


@cython.cfunc
def dotted_cimported_return(flag) -> c_types.ImportedType:  # no diagnostic
    if flag:
        return 1


# Explicit unions are Python object types, even when an arm is imported with cimport.
@cython.ccall
def optional_cimported_return(flag) -> Optional[ImportedType]:  # RET503
    if flag:
        return 1


@cython.ccall
def union_cimported_return(flag) -> Union[ImportedType, None]:  # RET503
    if flag:
        return 1


@cython.ccall
def pipe_cimported_return(flag) -> c_types.ImportedType | None:  # RET503
    if flag:
        return 1


@cython.annotation_typing(False)
@cython.ccall
def disabled_cimported_return(flag) -> ImportedType:  # RET503
    if flag:
        return 1


def python_cimported_return(flag) -> ImportedType:  # RET503
    if flag:
        return 1


# The cython module's known types retain their precise classification after cimport.
@cython.ccall
def cimported_cython_int_return(flag) -> c_cython.int:  # no diagnostic
    if flag:
        return 1


@cython.ccall
def cimported_cython_object_return(flag) -> c_cython.object:  # RET503
    if flag:
        return 1


@cython.ccall
def cimported_cython_list_return(flag) -> c_cython.list:  # RET503
    if flag:
        return []
