# F523: string-dot-format-extra-positional-arguments

# Python baseline
_ = "{0}".format(1, 2)  # F523

# cdef function
cdef cdef_f523():
    _ = "{0}".format(1, 2)  # F523

# cpdef function
cpdef cpdef_f523():
    _ = "{0}".format(1, 2)  # F523

# cdef class
cdef class F523Class:
    def py_method(self):
        _ = "{0}".format(1, 2)  # F523

    cdef cdef_method(self):
        _ = "{0}".format(1, 2)  # F523

    cpdef cpdef_method(self):
        _ = "{0}".format(1, 2)  # F523

# Negative case - should not report
_ = "{0}".format(1)
