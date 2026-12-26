# cython-rejects: "undeclared name not builtin"
# Cython analyzes every module-scope C declaration before any use, so a C type may
# be referenced above its own definition. `libcpp/string.pxd` spells `const string&`
# forty lines before `cdef cppclass string`.
cdef void consume(const Buffer &buf) noexcept:
    pass


cdef struct Buffer:
    int size


# Cython keeps a handful of Python 2 names as builtins at language level 3.
def legacy():
    return (unicode, basestring, unichr, xrange, intern, reload, getattr3)


# `Py_buffer` and `Py_complex` need no cimport.
cdef Py_buffer view
cdef Py_complex z


# `long` is not one of them: it is a builtin only at language level 2. It still
# resolves here, but as a C integer type keyword rather than as a Python name.
cdef long count


# `autotestdict`, on by default, injects a module-level `__test__` dict.
def doctests():
    return __test__


# C++ class bodies get an implicit `this`.
cdef extern from "node.h":
    cdef cppclass Node:
        Node *next()
        Node *self_ref()


# A C++ function template brings its own parameters into scope for both the return
# type and the signature: `Iter` below names nothing outside this declaration.
cdef extern from "<algorithm>" namespace "std":
    bint all_of[Iter, Pred](Iter first, Iter last, Pred pred)


# Cython resolves a string annotation against its own types and falls back to
# "Python object", so an annotation naming nothing is not an error.
def annotated(a: "no such type") -> "also missing":
    return a


# `except ValueError, error:` binds `error`, which stays bound after the handler,
# unlike `except ValueError as error:`.
def parse(text):
    try:
        return int(text)
    except ValueError, error:
        pass
    return error


# The target of `except ValueError, missing[0]:` reads `missing`, as the assignment
# `missing[0] = exc` would.
def except_comma_subscript_target():
    try:
        pass
    except ValueError, missing[0]:  # F821
        pass


cdef void cdef_except_comma_attribute_target():
    try:
        pass
    except ValueError, missing_object.error:  # F821
        pass


# A tuple target binds each of its names, which stay bound after the handler.
cpdef except_comma_tuple_target():
    try:
        pass
    except ValueError, (first, second):
        pass
    return first, second


cdef class ExceptCommaTargets:
    def method(self):
        try:
            pass
        except ValueError, self.error:
            pass
        except KeyError, missing_list[0]:  # F821
            pass
        return self.error


# `typeof` inspects an expression's compile-time type after Cython has analyzed the
# enclosing scope. Its operand can therefore refer to a local that is assigned later
# or has already been deleted.
from cython cimport typeof
cimport cython


def deferred_typeof():
    result = typeof(value)
    value = 1
    return result


def deleted_typeof():
    value = 1
    del value
    return cython.typeof(value)


def deferred_sizeof():
    result = sizeof(value)
    value = 1
    return result


def deleted_sizeof():
    value = 1
    del value
    return sizeof(value)


# A name that is never bound is still undefined in an unevaluated operand.
def broken_typeof():
    return typeof(missing_typeof_operand)  # F821


def broken_sizeof():
    return sizeof(missing_sizeof_operand)  # F821


# A name nothing defines is still undefined.
def broken():
    return definitely_missing  # F821


# Python baseline - undefined name
def python_undefined():
    return undefined_python  # F821


# cdef function - undefined name
cdef int cdef_undefined():
    return undefined_cdef  # F821


# cpdef function - undefined name
cpdef int cpdef_undefined():
    return undefined_cpdef  # F821


# cdef class - undefined name in method
cdef class CythonClass:
    def method(self):
        return undefined_cdef_class  # F821


# `except ... as name` unbinds the name when the handler ends. An unevaluated
# `typeof` or `sizeof` operand written inside the handler still refers to it.
def except_operand(call):
    try:
        call()
    except TypeError as exc:
        print(cython.typeof(exc), typeof(exc), sizeof(exc))
        print(typeof(not_the_handler_name))  # F821


cdef int cdef_except_operand(object call):
    try:
        call()
    except TypeError as exc:
        print(cython.typeof(exc), typeof(exc), sizeof(exc))
    return 0


cpdef int cpdef_except_operand(object call):
    try:
        call()
    except TypeError as exc:
        print(cython.typeof(exc), typeof(exc), sizeof(exc))
    return 0


cdef class ExceptOperandClass:
    cdef int method(self, object call):
        try:
            call()
        except TypeError as exc:
            print(cython.typeof(exc), typeof(exc), sizeof(exc))
        return 0


# Two handlers that bind the same name are each visible to their own operand.
def repeated_handler_name(call):
    try:
        call()
    except TypeError as exc:
        print(typeof(exc))
    except ValueError as exc:
        print(typeof(exc))


# `UNAME_SYSNAME`, `UNAME_NODENAME`, `UNAME_RELEASE`, `UNAME_VERSION` and
# `UNAME_MACHINE` are predefined in the compile-time environment, which Cython
# only consults in `IF`/`ELIF` conditions and `DEF` values.
IF UNAME_SYSNAME == "Windows":
    PLATFORM = "win"
ELIF UNAME_MACHINE == "arm64" and UNAME_NODENAME != UNAME_VERSION:
    PLATFORM = "arm"
ELSE:
    PLATFORM = "other"

DEF RELEASE = UNAME_RELEASE


cdef int cdef_platform():
    IF UNAME_SYSNAME == "Windows":
        return 1
    ELIF UNAME_MACHINE == "arm64":
        return 2
    ELSE:
        return 3


cpdef int cpdef_platform():
    IF UNAME_SYSNAME == "Windows":
        return 1
    ELIF UNAME_MACHINE == "arm64":
        return 2
    ELSE:
        return 3


cdef class PlatformClass:
    IF UNAME_SYSNAME == "Windows":
        cdef int windows
    ELIF UNAME_MACHINE == "arm64":
        cdef int arm


# Anywhere else they are ordinary undefined names, as is a misspelled one.
IF UNAME_SYSNAMES == "Windows":  # F821
    pass


def runtime_platform():
    return UNAME_SYSNAME  # F821


cdef int cdef_runtime_platform():
    return UNAME_MACHINE  # F821


cpdef int cpdef_runtime_platform():
    return UNAME_RELEASE  # F821


cdef class RuntimePlatformClass:
    cdef int method(self):
        return UNAME_VERSION  # F821


# `cython.declare(name=type)` declares each keyword name, like `cdef type name`.
def declare_keywords():
    cython.declare(first=cython.int, second=cython.double)
    first = 1
    return first, second


cdef int cdef_declare_keywords():
    cython.declare(first=cython.int, second=cython.double)
    first = 1
    return first + second


cpdef int cpdef_declare_keywords():
    cython.declare(first=cython.int, second=cython.double)
    first = 1
    return first + second


cdef class DeclareKeywordsClass:
    cdef int method(self):
        cython.declare(first=cython.int, second=cython.double)
        first = 1
        return first + second


# Only the statement form declares anything.
def declare_keywords_in_assignment():
    result = cython.declare(late=cython.int)
    return late  # F821


# An annotation naming a C value type declares a local, including for closures.
import cython as cy
from cython cimport pymutex as mutex_type


def annotated_closure():
    lock: cy.pymutex

    def inner():
        with lock:  # no diagnostic
            pass

    return inner


def imported_annotation_closure():
    lock: mutex_type

    def inner():
        return lock  # no diagnostic

    return inner


def numeric_annotation_closure():
    number: cy.double

    def inner():
        return number  # no diagnostic

    return inner


# Python object annotations do not initialize a local, nor do unresolved or shadowed types.
def object_annotation_closure():
    value: object

    def inner():
        return value  # F821

    return inner


def unknown_annotation_closure():
    value: MissingType  # F821

    def inner():
        return value  # F821

    return inner


def shadowed_annotation_closure(cy):
    value: cy.pymutex

    def inner():
        return value  # F821

    return inner


# A closure still cannot capture another function's local or a class attribute.
def separate_scope():
    value: cy.double


def unrelated_closure():
    def inner():
        return value  # F821

    return inner


cdef class AnnotatedAttribute:
    value: cy.double

    def method(self):
        def inner():
            return value  # F821
        return inner


def counted_comprehension_bounds():
    return [i for i from 0 <= i < missing_bound]  # F821
