# F524: string-dot-format-missing-arguments

# Python baseline
_ = "{0} {1}".format(1)  # F524

# cdef function
cdef cdef_f524():
    _ = "{0} {1}".format(1)  # F524

# cpdef function
cpdef cpdef_f524():
    _ = "{0} {1}".format(1)  # F524

# cdef class
cdef class F524Class:
    def py_method(self):
        _ = "{0} {1}".format(1)  # F524

    cdef cdef_method(self):
        _ = "{0} {1}".format(1)  # F524

    cpdef cpdef_method(self):
        _ = "{0} {1}".format(1)  # F524

# Negative case - should not report
_ = "{0} {1}".format(1, 2)
