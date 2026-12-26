# F508: percent-format-star-requires-sequence

# Python baseline
_ = "%(a)*d" % {"a": 1}  # F508

# cdef function
cdef cdef_f508():
    _ = "%(a)*d" % {"a": 1}  # F508

# cpdef function
cpdef cpdef_f508():
    _ = "%(a)*d" % {"a": 1}  # F508

# cdef class
cdef class F508Class:
    def py_method(self):
        _ = "%(a)*d" % {"a": 1}  # F508

    cdef cdef_method(self):
        _ = "%(a)*d" % {"a": 1}  # F508

    cpdef cpdef_method(self):
        _ = "%(a)*d" % {"a": 1}  # F508

# Negative case - should not report
_ = "%*d" % (1, 2)
