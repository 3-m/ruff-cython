# RET501: unnecessary-return-none

# Python baseline
def python_func(flag):
    if not flag:
        return
    return None  # RET501

# Negative case
def python_func_ok(flag):
    if not flag:
        return
    return

# cdef function with return type - object return type required
cdef object cdef_func(bint flag):
    if flag:
        return None
    return None  # not-applicable(cdef): RET501 is skipped for explicitly typed object return

# cpdef function with return type
cpdef object cpdef_func(bint flag):
    if flag:
        return None
    return None  # not-applicable(cpdef): RET501 is skipped for explicitly typed object return

# cdef class method
cdef class TestClass:
    def method(self, flag):
        if not flag:
            return
        return None  # RET501

# An untyped `cdef` function returns a Python object, so `return None` is redundant.
cdef untyped_func(bint flag):
    if flag:
        return
    return None  # RET501

# An untyped `cpdef` function also returns a Python object.
cpdef untyped_cpdef_func(bint flag):
    if flag:
        return
    return None  # RET501
