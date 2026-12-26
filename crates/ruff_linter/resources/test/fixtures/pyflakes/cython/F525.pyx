# F525: string-dot-format-mixing-automatic

# Python baseline
_ = "{} {0}".format(1, 2)  # F525

# cdef function
cdef cdef_f525():
    _ = "{} {0}".format(1, 2)  # F525

# cpdef function
cpdef cpdef_f525():
    _ = "{} {0}".format(1, 2)  # F525

# cdef class
cdef class F525Class:
    def py_method(self):
        _ = "{} {0}".format(1, 2)  # F525

    cdef cdef_method(self):
        _ = "{} {0}".format(1, 2)  # F525

    cpdef cpdef_method(self):
        _ = "{} {0}".format(1, 2)  # F525

# Negative case - should not report
_ = "{0} {1}".format(1, 2)
