# E712: true-false-comparison
import cython
from libc.string cimport strlen

x = True
if x == True:  # E712
    pass
if x:
    pass


# cdef version
cdef int cdef_f(object a):
    if a == True:  # E712
        return 1
    if a == False:  # E712
        return 0
    return -1


# cpdef version
cpdef int cpdef_f(object b):
    if b == True:  # E712
        return 1
    if b == False:  # E712
        return 0
    return -1


# Cython C-typed parameters are numeric values, not Python truth values.
def typed_parameter(int value):
    if value == True:
        pass


cdef int cdef_typed_parameter(int value):
    if value != False:
        return value
    return 0


# cdef class version
cdef class MyClass:
    def method(self, object c):
        if c == True:  # E712
            return 1
        if c == False:  # E712
            return 0
        return -1


cdef enum Color:
    RED


cdef int c_int
cdef long c_long
cdef double c_double
cdef Color c_enum
cdef int* c_pointer
cdef bint c_bint
cdef const bint c_const_bint

ctypedef bint flag_t
cdef flag_t c_typedef_bint
ctypedef flag_t chained_flag_t
cdef chained_flag_t c_chained_typedef_bint
ctypedef int int_t
cdef int_t c_typedef_int

# C value comparisons are numeric comparisons with 0 or 1, not truthiness
# comparisons.
if c_int == True:
    pass
if c_long != False:
    pass
if c_double == False:
    pass
if c_enum != True:
    pass
if c_pointer:
    pass

# bint comparisons are equivalent to truthiness checks.
if c_bint == True:  # E712
    pass
if c_bint != False:  # E712
    pass
if c_const_bint == True:  # E712
    pass
if c_typedef_bint != False:  # E712
    pass
if c_chained_typedef_bint == True:  # E712
    pass
if c_typedef_int != True:
    pass


def pure_python_annotations(
    value: cython.int, flag: cython.bint, obj: object
):
    if value == True:
        pass
    if flag == False:  # E712
        pass
    if obj != True:  # E712
        pass


untyped = 2
if untyped == True:  # E712
    pass


cdef int get_int():
    return 2


if get_int() == True:
    pass


cdef class AttributeHolder:
    cdef int c_value
    cdef bint b_value
    cdef object o_value


cdef AttributeHolder holder
if holder.c_value == True:
    pass
if holder.b_value == True:  # E712
    pass
if holder.o_value == True:  # E712
    pass
cdef object c_object
if c_object.value == True:  # E712
    pass
py_holder = object()
if py_holder.value == True:  # E712
    pass

values = {}
if values["value"] == True:  # E712
    pass


def python_function():
    return object()


if python_function() == True:  # E712
    pass


cdef object get_object():
    return object()


if get_object() == True:  # E712
    pass


cdef bint get_bint():
    return True


if get_bint() == True:  # E712
    pass


ctypedef object object_t
cdef object_t object_alias
if object_alias == True:  # E712
    pass


cdef char c
if strlen(&c) == True:  # E712
    pass


companion_value = 0
if companion_value == True:
    pass


def read_module_companion_value():
    if companion_value == True:
        pass


def read_companion_value_from_nested_function():
    global companion_value

    def read_global_value():
        if companion_value == True:
            pass

    read_global_value()


def shadow_module_companion_value():
    companion_value = 0
    if companion_value == True:  # E712
        pass


def nested_module_companion_shadow():
    companion_value = 0

    def read_local_value():
        if companion_value == True:  # E712
            pass


def companion_global_loop(values):
    global companion_value
    for index, companion_value in enumerate(values):
        if companion_value == True:
            pass


@cython.locals(local_value=cython.int)
def cython_locals_value():
    if local_value == True:
        pass


@cython.locals(object_value=cython.object)
def cython_locals_object():
    if object_value == True:  # E712
        pass


@cython.locals(flag=cython.bint)
def cython_locals_bint():
    if flag == True:  # E712
        pass


def cython_declare_bint():
    cython.declare(flag=cython.bint)
    if flag == True:  # E712
        pass


def cython_forward_bint():
    if cdef_flag == True:  # E712
        pass
    if annotated_flag == False:  # E712
        pass
    if declared_flag == True:  # E712
        pass
    cdef bint cdef_flag = True
    annotated_flag: cython.bint = False
    cython.declare(declared_flag=cython.bint)


def cython_comprehension_bint(bint flag):
    return [item for item in (1, 2) if flag == True]  # E712


@cython.annotation_typing(False)
def annotation_typing_decorator_disabled(value: cython.int):
    local_value: cython.int = 1
    if value == True:  # E712
        pass
    if local_value == False:  # E712
        pass


with cython.annotation_typing(False):
    def annotation_typing_context_disabled(value: cython.int):
        if value == True:  # E712
            pass

