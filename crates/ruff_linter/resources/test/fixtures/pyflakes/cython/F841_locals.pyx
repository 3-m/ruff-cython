# An unused Python local in a `def` is reported, but the fix is withheld: Cython
# infers C types for untyped locals, so deleting `lock = make_lock()` can also
# delete the destructor call that releases it at the end of the scope.
def f():
    unused = compute()  # F841
    lock = make_lock()  # F841
    return 1


def compute():
    return 0


def make_lock():
    return None


# An unused `cdef`-declared local is reported, with or without a value, unless its
# name marks it as a dummy variable.
def g():
    cdef int spare  # F841
    cdef double scale = 2.0  # F841
    cdef int *pointer = NULL  # F841
    cdef int _ignored = 0
    return 0


# Each declarator is classified independently, including pointer declarations.
ctypedef int (*Callback)(int)


def declaration_wording():
    cdef int bare, initialized = 1  # F841, F841
    cdef int *pointer  # F841: declared, not assigned
    cdef int (*callback)(int)  # F841: declared, not assigned
    cdef Callback initialized_callback = NULL  # F841: assigned


# Locals of a `cdef` function are checked like those of a `def` function. A
# declaration that a later assignment shadows is reported once, at the assignment.
cdef void c_locals():
    plain = 1  # F841
    cdef double declared = 2.0, reassigned  # F841
    reassigned = 1.0  # F841


cdef int c_used():
    cdef int total = 0
    for item in range(3):
        total += item
    return total


# The name bound by `except ValueError, error:` is reported when nothing uses it.
def h(text):
    try:
        return int(text)
    except ValueError, error:  # F841
        return 0


# A local read only by the target of `except ValueError, holder[0]:` is used, as it would be
# by the assignment `holder[0] = exc`.
def except_comma_subscript_target():
    holder = [None]
    try:
        pass
    except ValueError, holder[0]:
        pass


cdef void cdef_except_comma_attribute_target():
    holder = object()
    try:
        pass
    except ValueError, holder.error:
        pass


# `except ValueError, (first, second):` unpacks the exception, so like `first, second = exc` it
# does not report the unused `second`.
cpdef except_comma_tuple_target():
    try:
        pass
    except ValueError, (first, second):
        pass
    return first


cdef class ExceptCommaTargets:
    cdef void method(self):
        holder = [None]
        try:
            pass
        except ValueError, holder[0]:
            pass


# A local used only by an unevaluated `typeof` operand is still used.
from cython cimport typeof


def used_by_typeof():
    result = typeof(value)
    value = 1
    return result


# A declaration that types a comprehension variable of the same name is used.
def typed_comprehension(values, int n):
    cdef int i
    return [values[i] for i in range(n)]


# A declaration whose name only a nested function rebinds is still unused.
def shadowed_by_nested_function():
    cdef object key  # F841

    def nested(key):
        return key

    return nested


# cpdef function with unused locals
cpdef void cp_locals():
    unused_var = 1  # F841
    cdef int unused_cdef = 2  # F841
    return


# cdef class with unused locals
cdef class ClassWithLocals:
    cpdef method_unused(self):
        unused_method = 1  # F841
        cdef int unused_method_cdef = 2  # F841
        return


# An `except ... as name` used only by an unevaluated `typeof` or `sizeof` operand is
# used, and one that nothing mentions is still reported.
cimport cython


def except_operand(call):
    try:
        call()
    except TypeError as used:
        print(cython.typeof(used), typeof(used), sizeof(used))
    except ValueError as unused:  # F841
        pass


cdef int cdef_except_operand(object call):
    try:
        call()
    except TypeError as used:
        print(typeof(used))
    except ValueError as unused:  # F841
        pass
    return 0


cpdef int cpdef_except_operand(object call):
    try:
        call()
    except TypeError as used:
        print(typeof(used))
    except ValueError as unused:  # F841
        pass
    return 0


cdef class ExceptOperandClass:
    cdef int method(self, object call):
        try:
            call()
        except TypeError as used:
            print(typeof(used))
        except ValueError as unused:  # F841
            pass
        return 0


# A handler name reused by several handlers is used by the operand that follows it,
# not by a later handler's operand.
def repeated_handler_name(call):
    try:
        call()
    except TypeError as exc:
        print(typeof(exc))
    except ValueError as exc:  # F841
        pass


# A name declared with `cython.declare(name=type)` is a declaration like `cdef type name`.
def declared_keywords():
    cython.declare(spare=cython.int, used=cython.int)  # F841
    used = 1
    return used


# The positional form is an assignment, even when no initial value is passed.
def declared_positional():
    assigned = cython.declare(cython.int)  # F841: assigned
    initialized = cython.declare(cython.int, 1)  # F841: assigned


cdef int cdef_declared_keywords():
    cython.declare(spare=cython.int)  # F841
    return 0


cpdef int cpdef_declared_keywords():
    cython.declare(spare=cython.int)  # F841
    return 0


cdef class DeclaredKeywordsClass:
    cdef int method(self):
        cython.declare(spare=cython.int)  # F841
        return 0
