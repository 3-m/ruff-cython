# RET502: implicit-return-value

# Python baseline - bare return in one branch, value in another
def error_implicit():
    y = 1
    if not y:
        return  # RET502
    return 1

# OK: all branches explicit
def ok_explicit():
    if 1:
        return 1
    return 2

# cdef function with return type
cdef object cdef_error(bint flag):
    if flag:
        return 1
    return  # RET502

# cpdef function with return type
cpdef object cpdef_error(bint flag):
    if flag:
        return 2
    return  # RET502

# Cython rejects a bare `return` in a non-object C return type:
# cdef Py_ssize_t f(bint flag):
#     if flag:
#         return 1
#     return
cdef Py_ssize_t f(bint flag):
    if flag:
        return 1  # no diagnostic
    return 0  # no diagnostic

# Python object return types still allow RET502.
cdef list h(bint flag):
    if flag:
        return [1]
    return  # RET502

# cdef class method
cdef class CythonClass:
    def method(self):
        x = 1
        if x:
            return 1
        return  # RET502

# An untyped `cdef` function returns a Python object, so the bare `return` is implicit.
cdef untyped_error(bint flag):
    if flag:
        return 1
    return  # RET502

# A function returning an extension type returns a Python object, so `return None` is valid.
cdef CythonClass extension_type_error(bint flag):
    if flag:
        return CythonClass()
    return  # RET502
