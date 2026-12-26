# RET504: unnecessary-assign

# Python baseline
def error_unnecessary_assign():
    x = 1
    return x  # RET504

# OK: assign and use before return
def ok_with_usage():
    x = 2
    print(x)
    return x

# cdef function - object return required
cdef object cdef_error():
    cdef object result = 4
    return result  # RET504

# cpdef function - object return required
cpdef object cpdef_error():
    result = 6
    return result  # RET504

# Typed C declaration converts on return.
cdef int cdef_typed_ok():
    cdef int result = 42  # no diagnostic
    return result  # no diagnostic

# A value-less C declaration converts the value assigned later, so the assignment can't be inlined
# into the `return` without losing the conversion.
cdef object cdef_declared_double(int v):
    cdef double x
    x = v  # no diagnostic
    return x  # no diagnostic

cpdef object cpdef_declared_uchar(int n):
    cdef unsigned char b
    b = n  # no diagnostic
    return b  # no diagnostic

# An `object` declaration doesn't convert anything.
cdef object cdef_declared_object(int v):
    cdef object x
    x = v
    return x  # RET504

# A parameter with a C type converts the value assigned to it, too.
cdef object cdef_typed_parameter(double x):
    x = 1  # no diagnostic
    return x  # no diagnostic

cpdef object cpdef_typed_parameter(double x):
    x = 1  # no diagnostic
    return x  # no diagnostic

def def_typed_parameter(double x):
    x = 1  # no diagnostic
    return x  # no diagnostic

# In a Cython source file, a Python annotation also sets the C type: `float` is a C `double`,
# so `return x` returns `9007199254740992.0`, not the `int` that `x` was assigned.
cpdef object annotated_parameter(x: float):
    x = 2**53 + 1  # no diagnostic
    return x  # no diagnostic

cpdef object annotated_local():
    x: float = 0
    x = 2**53 + 1  # no diagnostic
    return x  # no diagnostic

cpdef object annotated_local_without_value():
    x: float
    x = 2**53 + 1  # no diagnostic
    return x  # no diagnostic

# An untyped `cdef` function has no C types to convert to.
cdef untyped_cdef(v):
    x = v
    return x  # RET504

# cdef class method
cdef class CythonClass:
    def method(self):
        result = 4
        return result  # RET504
