# RET505: superfluous-else-return

# Python baseline
def error_else_return():
    x = 1
    if x:
        return 1
    else:  # RET505
        return 2

# cdef function
cdef object cdef_error(bint flag):
    if flag:
        return 1
    else:  # RET505
        return 2

# cpdef function
cpdef object cpdef_error(bint flag):
    if flag:
        return 1
    else:  # RET505
        return 2

# cdef class method
cdef class CythonClass:
    def method(self):
        x = 4
        if x:
            return 1
        else:  # RET505
            return 2
