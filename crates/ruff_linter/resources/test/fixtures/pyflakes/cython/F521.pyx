# F521: string-dot-format-invalid-format

# Python baseline
_ = "{".format(1)  # F521

# cdef function
cdef cdef_f521():
    _ = "{".format(1)  # F521

# cpdef function
cpdef cpdef_f521():
    _ = "{".format(1)  # F521

# cdef class
cdef class F521Class:
    def py_method(self):
        _ = "{".format(1)  # F521

    cdef cdef_method(self):
        _ = "{".format(1)  # F521

    cpdef cpdef_method(self):
        _ = "{".format(1)  # F521

# Negative case - should not report
_ = "{}".format(1)
