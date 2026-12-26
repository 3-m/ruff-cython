# F505: percent-format-missing-argument - Python def baseline
_ = "%(a)s %(b)s" % {"a": 1}  # F505
_ = "%(a)s %(b)s" % {"a": 1, "b": 2}

# cdef function - should report
cdef void cdef_format_missing():
    _ = "%(a)s %(b)s" % {"a": 1}  # F505

# cpdef function - should report
cpdef object cpdef_format_missing():
    _ = "%(a)s %(b)s" % {"a": 1}  # F505
    return _

# cdef class - should report
cdef class MyClass:
    def method_format_missing(self):
        _ = "%(a)s %(b)s" % {"a": 1}  # F505
    
    cpdef method_format_missing_cpdef(self):
        _ = "%(a)s %(b)s" % {"a": 1}  # F505

# Negative case - all arguments provided
def all_provided():
    _ = "%(a)s %(b)s" % {"a": 1, "b": 2}
    return _
