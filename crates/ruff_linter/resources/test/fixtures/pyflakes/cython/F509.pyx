# F509: percent-format-unsupported-format-character

# Python baseline
_ = "%y" % (1,)  # F509

# cdef function
cdef cdef_f509():
    _ = "%y" % (1,)  # F509

# cpdef function
cpdef cpdef_f509():
    _ = "%y" % (1,)  # F509

# cdef class
cdef class F509Class:
    def py_method(self):
        _ = "%y" % (1,)  # F509

    cdef cdef_method(self):
        _ = "%y" % (1,)  # F509

    cpdef cpdef_method(self):
        _ = "%y" % (1,)  # F509

# Negative case - should not report
_ = "%d" % (1,)
