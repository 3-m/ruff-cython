# F507: percent-format-positional-count-mismatch

# Python baseline
_ = "%s %s" % (1,)  # F507

# cdef function
cdef cdef_f507():
    _ = "%s %s" % (1,)  # F507

# cpdef function
cpdef cpdef_f507():
    _ = "%s %s" % (1,)  # F507

# cdef class
cdef class F507Class:
    def py_method(self):
        _ = "%s %s" % (1,)  # F507

    cdef cdef_method(self):
        _ = "%s %s" % (1,)  # F507

    cpdef cpdef_method(self):
        _ = "%s %s" % (1,)  # F507

# Negative case - should not report
_ = "%s %s" % (1, 2)
