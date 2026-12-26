# F506: percent-format-mixed-positional-and-named

# Python baseline
_ = "%(a)s %s" % {"a": 1}  # F506

# cdef function
cdef cdef_f506():
    _ = "%(a)s %s" % {"a": 1}  # F506

# cpdef function
cpdef cpdef_f506():
    _ = "%(a)s %s" % {"a": 1}  # F506

# cdef class
cdef class F506Class:
    def py_method(self):
        _ = "%(a)s %s" % {"a": 1}  # F506

    cdef cdef_method(self):
        _ = "%(a)s %s" % {"a": 1}  # F506

    cpdef cpdef_method(self):
        _ = "%(a)s %s" % {"a": 1}  # F506

# Negative case - should not report
_ = "%(a)s %(b)s" % {"a": 1, "b": 2}
